//! Private, bounded reconnect reaction targets; no message bodies are stored.
//! Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
use anyhow::{anyhow, bail, Result};
use baileys_rs::types::{WaMessage, WaMessageKey};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, fs::{self, OpenOptions}, io::Write, path::{Path, PathBuf}};

const MAX_CHATS: usize = 32;
const MAX_AGE_MS: u64 = 24 * 60 * 60 * 1000;

#[derive(Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Target {
    remote: String,
    id: String,
    participant: Option<String>,
    from_me: bool,
    seen_ms: u64,
}

#[derive(Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Recent {
    chats: BTreeMap<String, Target>,
}

fn path(session: &Path) -> Result<PathBuf> {
    Ok(session.parent().ok_or_else(|| anyhow!("Missing private state"))?.join("reconnect-targets.json"))
}

impl Target {
    fn key(&self, chat: &str) -> Option<WaMessageKey> {
        let message = WaMessage { key: WaMessageKey {
            remote_jid: Some(self.remote.clone()), id: Some(self.id.clone()),
            participant: self.participant.clone(), from_me: Some(self.from_me),
            ..Default::default()
        }, ..Default::default() };
        super::reaction_target(&message, chat)
    }
}

impl Recent {
    pub fn load(session: &Path) -> Result<Self> {
        let path = path(session)?;
        let meta = match fs::symlink_metadata(&path) {
            Ok(meta) => meta,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Self::default()),
            Err(e) => return Err(e.into()),
        };
        if !meta.is_file() || meta.len() > 65536 { bail!("Invalid reconnect target file"); }
        #[cfg(unix)]
        {
            use std::os::unix::fs::{MetadataExt, PermissionsExt};
            if meta.nlink() != 1 || meta.permissions().mode() & 0o077 != 0 {
                bail!("Unsafe reconnect target file");
            }
        }
        let recent: Self = serde_json::from_slice(&fs::read(path)?)?;
        if recent.chats.len() > MAX_CHATS || recent.chats.iter().any(|(chat, target)| {
            target.key(chat).is_none() || !(super::valid_test_group(chat)
                || matter_baileys_rust::admission::canonical_user(chat).as_deref() == Some(chat.as_str()))
        }) { bail!("Invalid reconnect targets"); }
        Ok(recent)
    }

    pub fn targets(&self, now: u64) -> Vec<(String, WaMessageKey)> {
        self.chats.iter().filter_map(|(chat, target)| {
            if target.seen_ms > now || now - target.seen_ms > MAX_AGE_MS { return None; }
            Some((chat.clone(), target.key(chat)?))
        }).collect()
    }

    pub fn observe(&mut self, chat: &str, key: &WaMessageKey, now: u64) {
        let (Some(remote), Some(id), Some(from_me)) = (&key.remote_jid, &key.id, key.from_me) else { return; };
        if from_me { return; }
        self.chats.retain(|_, target| target.seen_ms <= now && now - target.seen_ms <= MAX_AGE_MS);
        self.chats.insert(chat.to_owned(), Target { remote: remote.clone(), id: id.clone(),
            participant: key.participant.clone(), from_me, seen_ms: now });
        if self.chats.len() > MAX_CHATS {
            if let Some(old) = self.chats.iter().min_by_key(|(_, target)| target.seen_ms).map(|(chat, _)| chat.clone()) {
                self.chats.remove(&old);
            }
        }
    }

    pub fn save(&self, session: &Path) -> Result<()> {
        let path = path(session)?;
        let data = serde_json::to_vec(self)?;
        let temp = path.with_extension(format!("{}.tmp", std::process::id()));
        let mut options = OpenOptions::new();
        options.write(true).create_new(true);
        #[cfg(unix)]
        { use std::os::unix::fs::OpenOptionsExt; options.mode(0o600); }
        let mut file = options.open(&temp)?;
        let result = file.write_all(&data).and_then(|()| file.sync_all()).and_then(|()| fs::rename(&temp, &path));
        if result.is_err() { let _ = fs::remove_file(temp); }
        result?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn latest_per_chat_survives_reload_and_expires() {
        let dir = std::env::temp_dir().join(format!("matter-recent-targets-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let session = dir.join("session.db");
        let chat = "120123456789@g.us";
        let mut recent = Recent::default();
        let mut key = WaMessageKey { remote_jid: Some(chat.into()), participant: Some("12345678901@lid".into()),
            id: Some("one".into()), from_me: Some(false), ..Default::default() };
        recent.observe(chat, &key, 100);
        key.id = Some("two".into());
        recent.observe(chat, &key, 200);
        recent.save(&session).unwrap();
        let recent = Recent::load(&session).unwrap();
        assert_eq!(recent.targets(201), vec![(chat.into(), key)]);
        assert!(recent.targets(200 + MAX_AGE_MS + 1).is_empty());
        fs::remove_dir_all(dir).unwrap();
    }
}
