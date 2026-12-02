//! Opt-in isolated developer eval. Never passes a live socket to untrusted JS.
//! Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
use anyhow::{anyhow, bail, Result};
use baileys_rs::{
    socket::MessagesSocket,
    types::WaMessage,
    utils::{build_interactive_message, AiRichBuilder, AnyMessageContent, InteractiveInput,
        MessageGenerationOptions, NativeButtonInput},
};
use serde::Deserialize;
use serde_json::{json, Value};
use std::{
    io::{Read, Write},
    process::{Command, Stdio},
    time::Duration,
};

const JS: &str = r#"
const vm = require('node:vm');
const fs = require('node:fs');
const input = JSON.parse(fs.readFileSync(0, 'utf8'));
const context = vm.createContext(Object.create(null), {
  codeGeneration: { strings: false, wasm: false }
});
vm.runInContext(
  'const ctx=Object.freeze({isGroup:' + (input.isGroup ? 'true' : 'false') + '});' +
  'const api=Object.freeze({' +
    'help:()=>["api.html(title,footer,html)","api.native(title,footer,html,url,disclaimer)","api.selector(body,title,first,second,wrap=true)"],' +
    'html:(title,footer,html)=>({__matter_action:{kind:"html",title,footer,html}}),' +
    'native:(title,footer,html,url,disclaimer="")=>({__matter_action:{kind:"native",title,footer,html,url,disclaimer}}),' +
    'selector:(body,title,first,second,wrap=true)=>({__matter_action:{kind:"selector",body,title,first,second,wrap}})' +
  '});', context, {timeout: 500});
(async()=>{
  try {
    let program;
    try { program = new vm.Script('(async()=>("use strict",(' + input.code + '\n)))()'); }
    catch (_) { program = new vm.Script('(async()=>{"use strict";\n' + input.code + '\n})()'); }
    const value = await program.runInContext(context,{timeout: 1000});
    const encoded = JSON.stringify({ok:true,value:value===undefined?null:value},
      (_k,v)=>typeof v==='bigint'?v.toString():v);
    if (Buffer.byteLength(encoded)>3800) throw Error('Resultado demasiado grande');
    process.stdout.write(encoded);
  } catch(e) {
    process.stdout.write(JSON.stringify({ok:false,error:String(e&&e.message||e).slice(0,500)}));
  }
})();
"#;

#[derive(Deserialize)]
struct Wire {
    ok: bool,
    value: Option<Value>,
    error: Option<String>,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase", deny_unknown_fields)]
enum Action {
    Html { title: String, footer: String, html: String },
    Native { title: String, footer: String, html: String, url: String, disclaimer: String },
    Selector { body: String, title: String, first: String, second: String, wrap: bool },
}

pub struct Outcome {
    pub report: String,
    pub sent: Option<(WaMessage, &'static str)>,
}

pub fn bounded(value: &str) -> String {
    let mut result = String::new();
    for c in value.chars() {
        if result.len() + c.len_utf8() > 1000 {
            result.push_str("…");
            break;
        }
        result.push(if c.is_control() { ' ' } else { c });
    }
    result
}

fn valid(value: &str, max: usize) -> bool {
    !value.is_empty() && value.len() <= max
        && !value.chars().any(|c| c.is_control() && c != '\n')
}

// The OS boundary is mandatory; Node vm is not itself a security boundary.
// No host home, /run, credentials, project, network, or inherited environment.
// If bubblewrap/user namespaces are unavailable, Eval fails closed.
fn evaluate(code: &str, group: bool) -> Result<Value> {
    if code.is_empty() || code.len() > 4000 || code.contains('\0') {
        bail!("Uso: =/>eval <expresión o bloque JavaScript>");
    }
    let input = serde_json::to_vec(&json!({"code":code,"isGroup":group}))?;
    let mut child = Command::new("/usr/bin/timeout")
        .env_clear()
        .args(["--kill-after=1s", "5s", "/usr/bin/prlimit",
            "--cpu=3", "--nproc=96", "--nofile=64", "--fsize=4194304", "--",
            "/usr/bin/bwrap", "--unshare-all", "--disable-userns",
            "--die-with-parent", "--new-session", "--clearenv", "--cap-drop", "ALL",
            "--ro-bind", "/usr/bin/node", "/usr/bin/node",
            "--ro-bind", "/usr/lib", "/usr/lib",
            "--ro-bind-try", "/usr/lib64", "/usr/lib64",
            "--symlink", "usr/lib", "/lib", "--symlink", "usr/lib64", "/lib64",
            "--proc", "/proc", "--dev", "/dev", "--size", "4194304", "--tmpfs", "/tmp",
            "--remount-ro", "/", "--chdir", "/tmp", "--",
            "/usr/bin/node", "--max-old-space-size=32", "--jitless", "-e", JS])
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null())
        .spawn().map_err(|_| anyhow!("Entorno Eval no disponible; requiere timeout, prlimit, bubblewrap y Node"))?;
    let result = (|| -> Result<Vec<u8>> {
        child.stdin.take().ok_or_else(|| anyhow!("Eval stdin no disponible"))?.write_all(&input)?;
        let mut output = Vec::new();
        child.stdout.take().ok_or_else(|| anyhow!("Eval stdout no disponible"))?
            .take(4001).read_to_end(&mut output)?;
        if output.len() > 4000 { bail!("Resultado excede el límite"); }
        Ok(output)
    })();
    if result.is_err() { let _ = child.kill(); }
    let status = child.wait()?;
    let output = result?;
    if !status.success() {
        bail!("Eval cancelado o entorno aislado no disponible; no se ejecuta fuera del aislamiento");
    }
    let wire: Wire = serde_json::from_slice(&output).map_err(|_| anyhow!("Respuesta Eval no válida"))?;
    if !wire.ok { bail!("{}", bounded(&wire.error.unwrap_or_else(|| "Error JavaScript".into()))); }
    Ok(wire.value.unwrap_or(Value::Null))
}

pub async fn run(messages: &MessagesSocket, chat: &str, original: &WaMessage, code: &str,
    html_enabled: bool, buttons_enabled: bool) -> Result<Outcome> {
    if code.is_empty() {
        return Ok(Outcome { report: "Estado: Disponible\nUso: =/>eval <JavaScript>\nEjemplo: =/>eval api.help()\nÁmbito: chat actual; sin acceso al servidor".into(), sent: None });
    }
    let code = code.to_owned();
    let group = chat.ends_with("@g.us");
    let result = tokio::task::spawn_blocking(move || evaluate(&code, group)).await
        .map_err(|_| anyhow!("Worker Eval no disponible"))??;
    let Some(action) = result.get("__matter_action") else {
        return Ok(Outcome { report: format!("Estado: Completado\nResultado: {}", bounded(&result.to_string())), sent: None });
    };
    let action: Action = serde_json::from_value(action.clone()).map_err(|_| anyhow!("Acción SDK no válida"))?;
    let creds = messages.socket.creds().await;
    let opts = MessageGenerationOptions {
        user_jid: creds.me.as_ref().map(|m| m.id.clone()),
        quoted: Some(Box::new(original.clone())),
        ..Default::default()
    };
    let (sent, family) = match action {
        Action::Html { title, footer, html } => {
            if !html_enabled || !valid(&title,128) || !valid(&footer,128) || !valid(&html,2048) {
                bail!("HTML deshabilitado o parámetros no válidos");
            }
            let sent = tokio::time::timeout(Duration::from_secs(20),
                messages.send_ai_rich_html(chat,title,footer,html,opts)).await?
                .map_err(|_| anyhow!("SDK rechazó HTML"))?;
            (sent, "HTML_TEST")
        }
        Action::Native { title, footer, html, url, disclaimer } => {
            if !html_enabled || !valid(&title,128) || !valid(&footer,128) || !valid(&html,2048)
                || !valid(&url,256) || !url.starts_with("https://") || url.chars().any(char::is_whitespace)
                || disclaimer.len()>128 || disclaimer.chars().any(char::is_control) {
                bail!("HTML nativo deshabilitado o parámetros no válidos");
            }
            let builder = AiRichBuilder::new().title(title).footer(footer).disclaimer(disclaimer)
                .add_native_html_section(html,url,vec![]);
            let sent = tokio::time::timeout(Duration::from_secs(20),
                messages.send_ai_rich(chat,&builder,opts)).await?
                .map_err(|_| anyhow!("SDK rechazó HTML nativo"))?;
            (sent, "HTML_NATIVE")
        }
        Action::Selector { body, title, first, second, wrap } => {
            if !buttons_enabled || !valid(&body,512) || !valid(&title,100)
                || !valid(&first,100) || !valid(&second,100) {
                bail!("Selector deshabilitado o parámetros no válidos");
            }
            let payload = build_interactive_message(&InteractiveInput {
                body: Some(body),
                buttons: vec![NativeButtonInput::SingleSelect {
                    title,
                    sections: json!([{"title":"Eval","rows":[
                        {"title":first,"id":"matter.test.one"},
                        {"title":second,"id":"matter.test.two"}
                    ]}]),
                }],
                wrap_view_once: wrap,
                ..Default::default()
            });
            let sent = tokio::time::timeout(Duration::from_secs(20),
                messages.send_message(chat, AnyMessageContent::Raw(payload),opts)).await?
                .map_err(|_| anyhow!("SDK rechazó selector"))?;
            (sent, "UI_TEST")
        }
    };
    Ok(Outcome { report: "Estado: SDK aceptó el envío\nResultado: ACK y visualización sin verificar".into(),
        sent: Some((sent, family)) })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn validates_action_boundary() {
        assert!(serde_json::from_value::<Action>(json!({"kind":"html","title":"a","footer":"b","html":"c"})).is_ok());
        assert!(serde_json::from_value::<Action>(json!({"kind":"html","title":"a","footer":"b","html":"c","target":"other"})).is_err());
        assert!(serde_json::from_value::<Action>(json!({"kind":"shell","command":"id"})).is_err());
        assert!(!valid("a\0b", 100));
        assert!(bounded(&"🌸".repeat(600)).len() <= 1003);
    }
}
