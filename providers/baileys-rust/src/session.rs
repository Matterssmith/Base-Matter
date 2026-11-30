//! Existing-session preflight. No automatic creation, conversion or pairing.
//! Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

use crate::{admission::canonical_user, control::Config};
use anyhow::{anyhow, bail, Result};
use baileys_rs::types::AuthenticationCreds;
use std::{fs, path::Path};

/// Validate the store without calling the upstream initializer (which would
/// silently generate new credentials on missing/corrupt JSON).
pub fn read_existing(dir: &Path, config: &Config) -> Result<AuthenticationCreds> {
    if !dir.is_absolute() || fs::canonicalize(dir)? != dir {
        bail!("Baileys auth directory must be canonical and absolute");
    }
    let info = fs::symlink_metadata(dir)?;
    if !info.is_dir() || info.file_type().is_symlink() {
        bail!("Invalid auth directory");
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        if info.permissions().mode() & 0o077 != 0 {
            bail!("Auth directory must be private");
        }
    }
    // Reject symlinks, subdirectories and hard-linked files in the flat store.
    for entry in fs::read_dir(dir)? {
        let info = fs::symlink_metadata(entry?.path())?;
        if !info.is_file() || info.file_type().is_symlink() {
            bail!("Unsafe entry in Baileys auth directory");
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::{MetadataExt, PermissionsExt};
            if info.nlink() != 1 || info.permissions().mode() & 0o077 != 0 {
                bail!("Baileys auth files must be private and unshared");
            }
        }
    }
    let path = dir.join("creds.json");
    let info = fs::symlink_metadata(&path)?;
    if !info.is_file() || info.len() == 0 || info.len() > 4 * 1024 * 1024 {
        bail!("Missing or oversized Baileys credentials");
    }
    let creds: AuthenticationCreds = serde_json::from_slice(&fs::read(path)?)
        .map_err(|_| anyhow!("Invalid Baileys credentials"))?;
    verify_identity(&creds, config)?;
    Ok(creds)
}

pub fn verify_identity(
    creds: &AuthenticationCreds,
    config: &Config,
) -> Result<(String, Option<String>)> {
    if !creds.registered {
        bail!("Baileys session is not registered; pairing disabled");
    }
    let me = creds.me.as_ref().ok_or_else(|| anyhow!("Missing session identity"))?;
    let pn = canonical_user(&me.id).ok_or_else(|| anyhow!("Invalid session PN"))?;
    let expected = format!("{}@s.whatsapp.net", config.phone);
    let lid = me.lid.as_deref().and_then(canonical_user).filter(|jid| jid.ends_with("@lid"));
    if pn != expected || (config.owner_jid != pn && lid.as_deref() != Some(config.owner_jid.as_str())) {
        bail!("Baileys session identity mismatch");
    }
    Ok((pn, lid))
}

/// Snapshot the private SDK store while the caller holds both session leases.
#[cfg(unix)]
pub fn snapshot_auth(dir: &Path) -> Result<()> {
    use sha2::{Digest, Sha256};
    use std::{
        io::Write,
        os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt, PermissionsExt},
        time::{SystemTime, UNIX_EPOCH},
    };
    use zeroize::Zeroizing;

    let root = dir
        .parent()
        .ok_or_else(|| anyhow!("Missing auth parent"))?
        .join("offline-backups");
    let info = fs::symlink_metadata(&root)?;
    if !info.is_dir() || info.permissions().mode() & 0o077 != 0 || fs::canonicalize(&root)? != root {
        bail!("Baileys backup root must be canonical and private");
    }
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
    let destination = root.join(format!("baileys-auth-{stamp}-{}", std::process::id()));
    fs::DirBuilder::new().mode(0o700).create(&destination)?;
    let result = (|| -> Result<()> {
        let mut hashes = std::collections::BTreeMap::new();
        let mut total = 0_u64;
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let name = entry
                .file_name()
                .into_string()
                .map_err(|_| anyhow!("Invalid auth entry name"))?;
            if name == "creds.owner.lock" {
                continue;
            }
            let info = fs::symlink_metadata(entry.path())?;
            if !name.ends_with(".json")
                || name == "SHA256SUMS.json"
                || !info.is_file()
                || info.nlink() != 1
                || info.permissions().mode() & 0o077 != 0
                || info.len() > 16 * 1024 * 1024
            {
                bail!("Unsafe auth entry");
            }
            total = total
                .checked_add(info.len())
                .ok_or_else(|| anyhow!("Auth snapshot size overflow"))?;
            if total > 256 * 1024 * 1024 || hashes.len() >= 50_000 {
                bail!("Auth snapshot exceeds safety limits");
            }
            let bytes = Zeroizing::new(fs::read(entry.path())?);
            if bytes.len() as u64 != info.len() {
                bail!("Auth entry changed during snapshot");
            }
            let path = destination.join(&name);
            let mut file = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(0o600)
                .open(&path)?;
            file.write_all(&bytes)?;
            file.sync_all()?;
            let copied = Zeroizing::new(fs::read(path)?);
            if *copied != *bytes {
                bail!("Auth snapshot verification failed");
            }
            hashes.insert(name, hex::encode(Sha256::digest(&*bytes)));
        }
        if !hashes.contains_key("creds.json") {
            bail!("Auth snapshot missing credentials");
        }
        let mut manifest = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(destination.join("SHA256SUMS.json"))?;
        serde_json::to_writer(&mut manifest, &hashes)?;
        manifest.sync_all()?;
        fs::File::open(&destination)?.sync_all()?;
        fs::File::open(&root)?.sync_all()?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_dir_all(&destination);
    }
    result
}

#[cfg(not(unix))]
pub fn snapshot_auth(_dir: &Path) -> Result<()> {
    bail!("Baileys pilot snapshot requires Unix private file permissions");
}

#[cfg(all(test, unix))]
mod snapshot_tests {
    use super::*;
    use std::{
        os::unix::fs::{DirBuilderExt, PermissionsExt},
        time::{SystemTime, UNIX_EPOCH},
    };

    #[test]
    fn snapshot_verifies_copy_and_excludes_lock() {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = fs::canonicalize(std::env::temp_dir())
            .unwrap()
            .join(format!("matter-auth-test-{stamp}-{}", std::process::id()));
        fs::DirBuilder::new().mode(0o700).create(&root).unwrap();
        let auth = root.join("auth");
        let backups = root.join("offline-backups");
        for dir in [&auth, &backups] {
            fs::DirBuilder::new().mode(0o700).create(dir).unwrap();
        }
        for name in ["creds.json", "session-test.json", "creds.owner.lock"] {
            let path = auth.join(name);
            fs::write(&path, b"{}").unwrap();
            fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
        }
        snapshot_auth(&auth).unwrap();
        let snapshot = fs::read_dir(&backups)
            .unwrap()
            .next()
            .unwrap()
            .unwrap()
            .path();
        assert_eq!(fs::read(snapshot.join("creds.json")).unwrap(), b"{}");
        assert!(snapshot.join("SHA256SUMS.json").is_file());
        assert!(!snapshot.join("creds.owner.lock").exists());
        fs::write(auth.join("unexpected"), b"private").unwrap();
        assert!(snapshot_auth(&auth).is_err());
        assert_eq!(fs::read_dir(&backups).unwrap().count(), 1);
        assert_eq!(fs::read(auth.join("creds.json")).unwrap(), b"{}");
        fs::remove_dir_all(root).unwrap();
    }
}
