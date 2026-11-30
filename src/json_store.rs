//! Private, versionable JSON transactions on a local filesystem.
//! Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].

use anyhow::{anyhow, bail, Result};
use serde::{de::DeserializeOwned, Serialize};
use std::{
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
};

const MAX_BYTES: u64 = 64 * 1024 * 1024;

pub struct JsonStore {
    path: PathBuf,
    lock_path: PathBuf,
}

fn private_file(path: &Path) -> Result<()> {
    let metadata = fs::symlink_metadata(path)?;
    if !metadata.is_file() || metadata.file_type().is_symlink() {
        bail!("Unsafe JSON storage file");
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::{MetadataExt, PermissionsExt};
        if metadata.nlink() != 1 || metadata.permissions().mode() & 0o077 != 0 {
            bail!("JSON storage file must be private and unshared");
        }
    }
    Ok(())
}

fn private_open(path: &Path, create_new: bool) -> Result<File> {
    let mut options = OpenOptions::new();
    options.read(true).write(true).create_new(create_new);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    Ok(options.open(path)?)
}

impl JsonStore {
    /// Only an existing, canonical, private directory is accepted.
    pub fn new(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref();
        let parent = path
            .parent()
            .ok_or_else(|| anyhow!("Missing JSON storage directory"))?;
        if !path.is_absolute() || fs::canonicalize(parent)? != parent || !parent.is_dir() {
            bail!("JSON storage directory must be absolute and canonical");
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            if fs::metadata(parent)?.permissions().mode() & 0o077 != 0 {
                bail!("JSON storage directory must be private");
            }
        }
        let name = path
            .file_name()
            .and_then(|s| s.to_str())
            .ok_or_else(|| anyhow!("Invalid JSON file name"))?;
        if !name.ends_with(".json") {
            bail!("JSON storage filename must end in .json");
        }
        Ok(Self {
            path: path.to_owned(),
            lock_path: parent.join(format!("{name}.lock")),
        })
    }

    fn lock(&self) -> Result<File> {
        let file = match private_open(&self.lock_path, true) {
            Ok(file) => file,
            Err(_) => {
                private_file(&self.lock_path)?;
                private_open(&self.lock_path, false)?
            }
        };
        file.lock()?;
        Ok(file)
    }

    fn read<T: DeserializeOwned>(&self) -> Result<T> {
        private_file(&self.path)?;
        let mut bytes = Vec::new();
        File::open(&self.path)?
            .take(MAX_BYTES + 1)
            .read_to_end(&mut bytes)?;
        if bytes.len() as u64 > MAX_BYTES {
            bail!("JSON storage exceeds size limit");
        }
        serde_json::from_slice(&bytes).map_err(|_| anyhow!("Invalid JSON storage document"))
    }

    fn write<T: Serialize>(&self, state: &T) -> Result<()> {
        let bytes = serde_json::to_vec(state)?;
        if bytes.len() as u64 > MAX_BYTES {
            bail!("JSON storage exceeds size limit");
        }
        let mut nonce = [0u8; 16];
        getrandom::fill(&mut nonce).map_err(|_| anyhow!("JSON storage nonce unavailable"))?;
        let parent = self
            .path
            .parent()
            .ok_or_else(|| anyhow!("Missing JSON directory"))?;
        let tmp = parent.join(format!(".matter-json-{}.tmp", hex::encode(nonce)));
        let mut file = private_open(&tmp, true)?;
        let result = (|| -> Result<()> {
            file.write_all(&bytes)?;
            file.sync_all()?;
            drop(file);
            fs::rename(&tmp, &self.path)?;
            #[cfg(unix)]
            File::open(parent)?.sync_all()?;
            Ok(())
        })();
        if result.is_err() {
            let _ = fs::remove_file(&tmp);
        }
        result
    }

    /// Explicit initialization only; never replace existing or corrupt state.
    pub fn initialize<T: Serialize>(&self, state: &T) -> Result<()> {
        let _lock = self.lock()?;
        match fs::symlink_metadata(&self.path) {
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => self.write(state),
            Err(error) => Err(error.into()),
            Ok(_) => bail!("JSON storage already exists"),
        }
    }

    pub fn snapshot<T: DeserializeOwned>(&self) -> Result<T> {
        let _lock = self.lock()?;
        self.read()
    }

    /// Cross-process lock, read/validate/mutate, atomic replacement and fsync.
    /// Failed closures never commit. A post-rename I/O error is uncertain;
    /// callers must re-read rather than retrying a non-idempotent operation.
    pub fn transaction<T, R>(&self, change: impl FnOnce(&mut T) -> Result<R>) -> Result<R>
    where
        T: DeserializeOwned + Serialize,
    {
        self.transaction_if_changed(|state| change(state).map(|result| (result, true)))
    }

    /// A false change flag leaves the original document untouched.
    /// The callback must not perform external side effects.
    pub fn transaction_if_changed<T, R>(
        &self,
        change: impl FnOnce(&mut T) -> Result<(R, bool)>,
    ) -> Result<R>
    where
        T: DeserializeOwned + Serialize,
    {
        let _lock = self.lock()?;
        let mut state: T = self.read()?;
        let (result, changed) = change(&mut state)?;
        if changed {
            self.write(&state)?;
        }
        Ok(result)
    }
}
