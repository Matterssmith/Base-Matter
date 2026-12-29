//! Local command-only trace, reusing the original Matter theme.
//! Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
use baileys_rs::{socket::WaSocket, types::WaMessage};
use matter_baileys_rust::{admission::canonical_user, classic_template};
use std::{collections::HashMap, io::IsTerminal, sync::{atomic::{AtomicU64, Ordering}, Mutex, OnceLock}, time::{Duration, Instant}};
use tokio::time::timeout;

const CONSOLE_ARGS_LIMIT: usize = 22;

fn console_field(value: &str, limit: usize) -> String {
    let mut chars = value.chars().filter(|c| {
        !c.is_control()
            && !matches!(*c, '\u{061c}' | '\u{200b}'..='\u{200f}' | '\u{202a}'..='\u{202e}' | '\u{2060}'..='\u{206f}')
    });
    let mut cleaned: String = chars.by_ref().take(limit).collect();
    if chars.next().is_some() && limit > 0 {
        cleaned.pop();
        cleaned.push('…');
    }
    if cleaned.trim().is_empty() {
        "-".to_owned()
    } else {
        cleaned
    }
}

fn console_identity(value: &str) -> String {
    // Only canonical routing identifiers, never arbitrary message content.
    let Some((account, domain)) = value.split_once('@') else {
        return "-".to_owned();
    };
    if account.is_empty()
        || value.len() > 128
        || !account
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._:-".contains(&b))
        || !matches!(domain, "s.whatsapp.net" | "g.us" | "lid" | "newsletter")
    {
        return "-".to_owned();
    }
    value.to_owned()
}

fn recognized_command(text: &str) -> bool {
    if !text.starts_with("=/>") {
        return false;
    }
    let verb = text.split_whitespace().next().unwrap_or_default();
    matches!(
        verb,
        "=/>menu"
            | "=/>menú"
            | "=/>status"
            | "=/>estado"
            | "=/>vault"
            | "=/>register"
            | "=/>help"
            | "=/>ayuda"
            | "=/>h"
            | "=/>set"
            | "=/>unset"
            | "=/>role"
            | "=/>roles"
            | "=/>audit"
            | "=/>start"
            | "=/>add"
            | "=/>add++"
            | "=/>test"
            | "=/>matter"
            | "=/>update"
            | "=/>restart"
            | "=/>reload"
            | "=/>codex"
            | "=/>eval"
            | "=/>anti"
            | "=/>ping"
            | "=/>bot"
            | "=/>group"
            | "=/>grupo"
            | "=/>credits"
            | "=/>creditos"
            | "=/>créditos"
    )
}

fn console_command(text: &str) -> String {
    let mut parts = text.split_whitespace();
    let verb = parts.next().unwrap_or_default();
    if !recognized_command(text) {
        return String::new();
    }
    // Never print arbitrary tokens, quoted payloads, targets or credentials.
    // Only a finite vocabulary of public command syntax is eligible.
    let mut preview = String::new();
    for arg in parts {
        let safe = match verb {
            "=/>menu" | "=/>menú" | "=/>help" | "=/>ayuda" | "=/>h" => matches!(
                arg,
                "matter"
                    | "classic"
                    | "modern"
                    | "web"
                    | "buttons"
                    | "all"
                    | "todo"
                    | "anti"
                    | "control"
                    | "system"
                    | "config"
                    | "owner"
                    | "help"
                    | "ia"
                    | "admin"
                    | "economy"
                    | "downloads"
                    | "fun"
                    | "gacha"
                    | "games"
                    | "group"
                    | "info"
                    | "links"
                    | "main"
                    | "mode"
                    | "profile"
                    | "reactions"
                    | "search"
                    | "sockets"
                    | "utils"
                    | "page"
                    | "1"
                    | "2"
                    | "3"
                    | "4"
                    | "5"
                    | "6"
                    | "7"
                    | "8"
                    | "status"
                    | "ping"
                    | "set"
                    | "role"
            ),
            "=/>bot" | "=/>group" | "=/>grupo" | "=/>status" | "=/>estado" => matches!(
                arg,
                "on" | "off"
                    | "inherit"
                    | "encender"
                    | "apagar"
                    | "heredar"
                    | "group"
                    | "private"
                    | "channel"
                    | "community"
                    | "--mod"
                    | "--global"
                    | "--chat"
                    | "--socket"
                    | "--user"
                    | "--debug"
                    | "status"
                    | "estado"
            ),
            "=/>set" | "=/>unset" | "=/>anti" => matches!(
                arg,
                "role"
                    | "owner"
                    | "admin"
                    | "anti"
                    | "link"
                    | "on"
                    | "off"
                    | "inherit"
                    | "--mod"
                    | "--global"
                    | "--debug"
                    | "menu"
                    | "style"
                    | "lang"
                    | "language"
                    | "matter"
                    | "classic"
                    | "modern"
                    | "none"
                    | "web"
                    | "buttons"
                    | "es"
                    | "en"
                    | "audit"
                    | "--except"
                    | "--include"
                    | "alerts" | "reaction" | "text" | "processing" | "success" | "admission" | "denied" | "error" | "update" | "manual" | "restart" | "reload" | "ping" | "1" | "2" | "3" | "4"
            ),
            "=/>test" => matches!(
                arg,
                "ui" | "row"
                    | "html" | "nativo" | "native"
                    | "ack"
                    | "a"
                    | "b"
                    | "one"
                    | "two"
                    | "audio"
                    | "mp4"
                    | "link"
            ),
            "=/>ping" => matches!(arg, "1" | "2" | "3" | "4" | "quick" | "detail" | "detalle" | "detallado"),
            "=/>vault" => matches!(arg, "status" | "test"),
            "=/>register" => arg == "start",
            "=/>add++" => arg == "snapshot",
            _ => false,
        };
        if !preview.is_empty() {
            preview.push(' ');
        }
        if !safe {
            preview.push('…');
            break;
        }
        preview.push_str(arg);
        if preview.chars().count() > CONSOLE_ARGS_LIMIT {
            break;
        }
    }
    if preview.is_empty() {
        verb.to_owned()
    } else {
        format!("{verb} {}", console_field(&preview, CONSOLE_ARGS_LIMIT))
    }
}

fn console_color(value: &str, palette: &str) -> String {
    if std::io::stdout().is_terminal()
        && std::env::var_os("NO_COLOR").is_none()
        && !matches!(std::env::var("TERM").as_deref(), Ok("dumb"))
    {
        let color = classic_template::console_palette(palette);
        format!("\x1b[{color}m{value}\x1b[0m")
    } else {
        value.to_owned()
    }
}

fn console_row(body: &str, last: bool) -> String {
    let template = if last {
        classic_template::console_template("last-row")
    } else {
        classic_template::console_template("row")
    };
    classic_template::render(template, &[("BODY", body)])
        .trim_end_matches('\n')
        .to_owned()
}


type GroupDisplay = (String, String, String, &'static str);
type MetadataCache = HashMap<(String, String), (Instant, GroupDisplay)>;

async fn group_display(socket: &WaSocket, chat: &str, sender: &str) -> GroupDisplay {
    let fallback = ("-".into(), "-".into(), console_identity(sender), "Sin verificar");
    if !chat.ends_with("@g.us") { return fallback; }
    static CACHE: OnceLock<Mutex<MetadataCache>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    let key = (chat.to_owned(), sender.to_owned());
    if let Some(value) = cache.lock().ok().and_then(|c| c.get(&key)
        .filter(|(at, _)| at.elapsed() < Duration::from_secs(300)).map(|(_, value)| value.clone())) {
        return value;
    }
    let Ok(Ok(metadata)) = timeout(Duration::from_millis(500), socket.group_metadata(chat)).await else {
        return fallback;
    };
    let mut matches = metadata.participants.iter().filter(|p| {
        [Some(p.id.as_str()), p.phone_number.as_deref(), p.lid.as_deref()]
            .into_iter().flatten().any(|id| canonical_user(id).as_deref() == Some(sender))
    });
    let participant = matches.next().filter(|_| matches.next().is_none());
    let username = participant.and_then(|p| p.username.as_deref()).map(|s| console_field(s, 12)).unwrap_or_else(|| "-".into());
    let identity = participant.and_then(|p| p.lid.as_deref()).and_then(canonical_user)
        .filter(|id| id.ends_with("@lid")).unwrap_or_else(|| fallback.2.clone());
    let role = match participant {
        Some(p) if matches!(p.admin.as_deref(), Some("admin" | "superadmin")) => "Admin WA",
        Some(_) => "Miembro WA",
        None => "Sin verificar",
    };
    let value = (console_field(&metadata.subject, 18), username, identity, role);
    if let Ok(mut c) = cache.lock() {
        if c.len() >= 256 { c.clear(); }
        c.insert(key, (Instant::now(), value.clone()));
    }
    value
}

pub struct Trace {
    id: u64,
    started: Instant,
    enabled: bool,
    tx: Mutex<Vec<String>>,
}
impl Trace {
    pub fn new(started: Instant) -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        Self { id: NEXT.fetch_add(1, Ordering::Relaxed), started,
            enabled: std::env::var("MATTER_WA_DIAG").as_deref() != Ok("0"),
            tx: Mutex::new(Vec::new()) }
    }
    pub async fn send<T,E>(&self, kind: &str, duration: Duration, future: impl std::future::Future<Output=Result<T,E>>) -> Result<Result<T,E>, tokio::time::error::Elapsed> {
        let started = Instant::now();
        let result = timeout(duration, future).await;
        if self.enabled {
            let (status,color) = match &result {
                Ok(Ok(_)) if kind.starts_with("HTML") || kind == "BOTONES" => ("ACEPTADO", "warning"),
                Ok(Ok(_)) => ("OK", "tx_ok"),
                Ok(Err(_)) => ("ERROR", "tx_error"),
                Err(_) => ("TIMEOUT?", "tx_timeout"),
            };
            if let Ok(mut tx) = self.tx.lock() {
                tx.push(format!("{kind}:{} {}ms", console_color(status,color),started.elapsed().as_millis()));
            }
        }
        result
    }

    // Measure completion before metadata queries. Display roles never authorize commands.
    pub async fn finish(&self, socket: &WaSocket, message: &WaMessage, text: &str, chat: &str, sender: &str, global: bool, owner: bool, ipc: &str, state: &str, client_unverified: bool) {
        if !self.enabled { return; }
        let elapsed = self.started.elapsed().as_millis().to_string();
        let clock = message.message_timestamp.unwrap_or(0) % 86400;
        let (h,m,s) = (clock / 3600, clock / 60 % 60, clock % 60);
        let (group,username,identity,wa_role) = group_display(socket,chat,sender).await;
        let name = console_field(message.push_name.as_deref().unwrap_or("-"), 18);
        let user = if username == "-" { name } else { classic_template::console_layout("username", &[("NAME",&name),("USERNAME",&username)]) };
        let matter_role = if global { "Owner global" } else if owner { "Owner socket" } else { "Sin verificar" };
        let wa_color = match wa_role { "Admin WA"=>"admin", "Miembro WA"=>"member", _=>"muted" };
        let scope = if chat.ends_with("@g.us") {
            classic_template::console_layout("group", &[("LABEL",&console_color(classic_template::console_label("group"),"scope")),("GROUP",&group),("CHAT",&console_identity(chat))])
        } else {
            classic_template::console_layout("private", &[("LABEL",&console_color(classic_template::console_label("private"),"scope")),("CHAT",&console_identity(chat))])
        };
        let origin = if message.message.as_ref().is_some_and(|p| p.interactive_response_message.is_some() || p.buttons_response_message.is_some() || p.list_response_message.is_some()) { "botón" } else { "texto" };
        let header = classic_template::render(classic_template::console_template("header"), &[("EVENT",&format!("#{:04}",self.id)),("CLOCK",&format!("{h:02}:{m:02}:{s:02}Z")),("ORIGIN",origin)]);
        let color = match state { "ACEPTADO"|"AUTORIZADO"=>"success","IGNORADO"|"DUPLICADO"=>"muted","HTML SIN VERIFICAR"|"BOTONES SIN VERIFICAR"|"INCIERTO"|"DENEGADO"|"EN CURSO"=>"warning",_=>"error" };
        let mut rows = vec![
            classic_template::console_layout("command",&[("COMMAND",&console_color(&console_command(text),"command"))]),
            classic_template::console_layout("user_identity",&[("LABEL",&console_color(classic_template::console_label("user"),"label")),("USER",&console_color(&user,"value")),("ID",&console_color(&identity,"identity"))]),
            classic_template::console_layout("ranks",&[("WA",&console_color(wa_role,wa_color)),("MATTER",&console_color(matter_role,if global||owner {"owner"} else {"muted"}))]),
            scope,
            classic_template::console_layout("ipc",&[("IPC",&console_color(ipc,if ipc.starts_with("OK") {"tx_ok"} else {"tx_error"})),("STATE",&console_color(state,color)),("ELAPSED",&elapsed)]),
        ];
        let tx = self.tx.lock().map(|v| v.clone()).unwrap_or_default();
        if tx.is_empty() { rows.push(classic_template::console_layout("tx",&[("STAGE","-")])); }
        for item in tx.iter().take(4) { rows.push(classic_template::console_layout("tx",&[("STAGE",item)])); }
        if tx.len()>4 { rows.push(classic_template::console_layout("tx_more",&[("COUNT",&(tx.len()-4).to_string())])); }
        if client_unverified { rows.push(classic_template::console_layout("client",&[])); }
        let last = rows.len()-1;
        let body = rows.iter().enumerate().map(|(i,row)| console_row(row,i==last)).collect::<Vec<_>>().join("\n");
        let footer = classic_template::expand(classic_template::console_template("footer"));
        println!("{}\n{body}\n{}",console_color(header.trim_end_matches('\n'),"frame"),console_color(footer.trim_end_matches('\n'),"frame"));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn command_preview_hides_payloads_and_control_sequences() {
        assert_eq!(console_command("=/>codex private payload"),"=/>codex …");
        assert_eq!(console_command("=/>eval"),"=/>eval");
        assert_eq!(console_command("=/>eval 2+2"),"=/>eval …");
        assert_eq!(console_command("=/>ping 4"),"=/>ping 4");
        assert_eq!(console_command("=/>set alerts reaction"),"=/>set alerts reaction");
        assert_eq!(console_command("hello"),"");
        assert_eq!(console_field("ab\x1b\ncd",18),"abcd");
    }
}
