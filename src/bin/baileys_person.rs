//! Local, explicitly authorized alpha person/session bootstrap.
//! Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

use anyhow::{bail, Result};
use std::path::{Path, PathBuf};

#[cfg(unix)]
mod unix {
    use super::*;
    use anyhow::anyhow;
    use matter_base::{
        users::{
            ExternalIdentity, UserAction, UserAuthorizationRequest, UserAuthorizer, UserPrincipal,
        },
        SessionRegistry, UserRegistry,
    };
    use std::{
        fs::{self, DirBuilder, File, OpenOptions},
        io::Write,
        os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt, PermissionsExt},
    };

    struct LocalOwner<'a> {
        owner: &'a str,
        identity: &'a ExternalIdentity,
    }

    impl UserAuthorizer for LocalOwner<'_> {
        fn authorize(&self, request: &UserAuthorizationRequest<'_>) -> Result<()> {
            if request.principal_id != self.owner {
                bail!("Unexpected local owner");
            }
            match request.action {
                UserAction::Create if request.user_id.is_none() => Ok(()),
                UserAction::ResolveIdentity | UserAction::LinkIdentity
                    if request.external_identity == Some(self.identity) =>
                {
                    Ok(())
                }
                _ => bail!("Local bootstrap does not grant other user capabilities"),
            }
        }
    }

    fn private_dir(path: &Path, create: bool) -> Result<()> {
        match fs::symlink_metadata(path) {
            Err(err) if err.kind() == std::io::ErrorKind::NotFound && create => {
                DirBuilder::new().mode(0o700).create(path)?;
            }
            Err(err) => return Err(err.into()),
            Ok(_) => {}
        }
        let info = fs::symlink_metadata(path)?;
        if !info.is_dir()
            || info.permissions().mode() & 0o077 != 0
            || fs::canonicalize(path)? != path
        {
            bail!("Unsafe person/session directory");
        }
        Ok(())
    }

    fn private_file(path: &Path, create: bool) -> Result<()> {
        match fs::symlink_metadata(path) {
            Err(err) if err.kind() == std::io::ErrorKind::NotFound && create => {
                OpenOptions::new()
                    .write(true)
                    .create_new(true)
                    .mode(0o600)
                    .open(path)?;
            }
            Err(err) => return Err(err.into()),
            Ok(_) => {}
        }
        let info = fs::symlink_metadata(path)?;
        if !info.is_file() || info.nlink() != 1 || info.permissions().mode() & 0o077 != 0 {
            bail!("Unsafe local identity file");
        }
        Ok(())
    }

    pub(super) fn resolve(root: &Path, owner: &str, create: bool) -> Result<PathBuf> {
        private_dir(root, false)?;
        let pointer = root.join("baileys-person-session");
        let exists = match fs::symlink_metadata(&pointer) {
            Ok(_) => true,
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => false,
            Err(err) => return Err(err.into()),
        };
        if !exists && !create {
            bail!("No local person/session binding");
        }
        // Legacy credentials remain untouched. No implicit import or identity merge.
        if create && !exists && fs::symlink_metadata(root.join("baileys-auth")).is_ok() {
            bail!("Existing legacy Baileys store requires explicit verified migration");
        }
        let user_db = root.join("baileys-persons.db");
        let session_db = root.join("baileys-person-sessions.db");
        private_file(&user_db, create && !exists)?;
        private_file(&session_db, create && !exists)?;
        let users = UserRegistry::open_sqlite(&user_db)?;
        let sessions = SessionRegistry::open(&session_db)?;
        // This local pilot identity comes from the existing host-provisioned
        // control owner, not a WhatsApp number or user-supplied chat text.
        let identity = ExternalIdentity::new("matter-alpha-local-owner", owner)?;
        let authorizer = LocalOwner {
            owner,
            identity: &identity,
        };
        let principal = UserPrincipal::new(owner, &authorizer)?;
        let person = match users.resolve_identity(&identity, &principal)? {
            Some(id) => id,
            None if create && !exists => {
                let id = users.create_user(&principal)?;
                users.link_identity(&id, &identity, &principal)?;
                id
            }
            None => bail!("Local person identity is not registered"),
        };
        let session = if exists {
            private_file(&pointer, false)?;
            if fs::metadata(&pointer)?.len() > 128 {
                bail!("Invalid person/session binding");
            }
            let text = fs::read_to_string(&pointer)?;
            let parts: Vec<_> = text.split_whitespace().collect();
            let [stored_person, stored_session] = parts.as_slice() else {
                bail!("Invalid person/session binding");
            };
            if *stored_person != person {
                bail!("Person/session owner mismatch");
            }
            (*stored_session).to_owned()
        } else {
            sessions
                .register_person_session(&person, "whatsapp")?
                .socket_id
        };
        let relative = sessions.baileys_auth_namespace(&session, &person)?;
        let path = root.join(relative);
        let session_root = path
            .parent()
            .ok_or_else(|| anyhow!("Missing session directory"))?;
        let relative_parent = session_root.strip_prefix(root)?;
        let mut parent = root.to_path_buf();
        for component in relative_parent.components() {
            parent.push(component);
            private_dir(&parent, create)?;
        }
        private_dir(&session_root.join("offline-backups"), create)?;
        if !exists {
            let mut file = OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(0o600)
                .open(&pointer)?;
            writeln!(file, "{person}\n{session}")?;
            file.sync_all()?;
            File::open(root)?.sync_all()?;
        }
        Ok(path)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn repeat_owner_bootstrap_preserves_person_and_session() {
            let mut suffix = [0u8; 16];
            getrandom::fill(&mut suffix).unwrap();
            let root = std::env::temp_dir().join(format!("matter-person-{}", hex::encode(suffix)));
            DirBuilder::new().mode(0o700).create(&root).unwrap();
            let root = fs::canonicalize(root).unwrap();
            let first = resolve(&root, "owner-local", true).unwrap();
            let again = resolve(&root, "owner-local", true).unwrap();
            assert_eq!(first, again);
            assert_eq!(first, resolve(&root, "owner-local", false).unwrap());
            assert!(!first.exists());
            assert!(resolve(&root, "different-owner", false).is_err());
            assert!(first.to_string_lossy().contains("/persons/usr_"));
            assert!(first.to_string_lossy().contains("/sessions/ses_"));
            fs::remove_dir_all(root).unwrap();
        }
    }
}

pub fn resolve(root: &Path, owner: &str, create: bool) -> Result<PathBuf> {
    #[cfg(unix)]
    {
        unix::resolve(root, owner, create)
    }
    #[cfg(not(unix))]
    {
        let _ = (root, owner, create);
        bail!("Local Baileys person bootstrap requires Unix private storage")
    }
}
