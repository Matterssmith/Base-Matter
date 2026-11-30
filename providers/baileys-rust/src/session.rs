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
