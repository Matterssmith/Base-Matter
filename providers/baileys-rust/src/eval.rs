//! Native Rust developer eval. Never passes a live socket to evaluated code.
//! Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
use anyhow::{anyhow, bail, Result};
use baileys_rs::{
    socket::MessagesSocket,
    types::WaMessage,
    utils::{build_interactive_message, AnyMessageContent, InteractiveInput,
        MessageGenerationOptions, NativeButtonInput},
};
use matter_baileys_rust::rich_metadata;
use serde::Deserialize;
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    env, fs,
    io::{Read, Write},
    path::{Component, Path, PathBuf},
    process::{Command, Stdio},
    time::Duration,
};

const RUST_API: &str = r#"
mod api {
    use serde_json::{json, Value};
    pub struct Action(Value);
    impl std::fmt::Debug for Action {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            write!(f, "MATTER_ACTION_V1:{}", self.0)
        }
    }
    pub fn help() -> [&'static str; 5] {
        ["api::html(title, footer, html)",
         "api::native(title, footer, html, url, disclaimer)",
         "api::selector(body, title, first, second, wrap)",
         "api::sheet(title, tab, html)",
         "Imports: baileys_rs, matter_baileys_rust, matter_base, prost, tokio, serde_json"]
    }
    pub fn html(title: &str, footer: &str, html: &str) -> Action {
        Action(json!({"kind":"html","title":title,"footer":footer,"html":html}))
    }
    pub fn native(title: &str, footer: &str, html: &str, url: &str, disclaimer: &str) -> Action {
        Action(json!({"kind":"native","title":title,"footer":footer,"html":html,"url":url,"disclaimer":disclaimer}))
    }
    pub fn sheet(title: &str, tab: &str, html: &str) -> Action {
        Action(json!({"kind":"sheet","title":title,"tab":tab,"html":html}))
    }
    pub fn selector(body: &str, title: &str, first: &str, second: &str, wrap: bool) -> Action {
        Action(json!({"kind":"selector","body":body,"title":title,"first":first,"second":second,"wrap":wrap}))
    }
}
"#;

const WORKER: &str = r#"
exec 2>&1
cat > /work/eval.rs || exit 70
/toolchain/bin/rustc --sysroot /toolchain --edition=2021 --crate-name matter_eval --color never -A warnings -C debuginfo=0 -L dependency=/deps "$@" /work/eval.rs -o /work/eval || exit 71
/usr/bin/timeout --kill-after=1s 3s /work/eval || exit 72
"#;

#[derive(Deserialize)]
struct Artifacts {
    sysroot: PathBuf,
    externs: BTreeMap<String, PathBuf>,
    native: Vec<PathBuf>,
}

enum Evaluated {
    Text(String),
    Action(Value),
}

fn source(code: &str, group: bool) -> String {
    format!(
        "#![allow(unused_imports, dead_code)]\n{RUST_API}\nmod ctx {{ pub const IS_GROUP: bool = {group}; }}\nfn main() {{\n tokio::runtime::Builder::new_current_thread().enable_all().build().unwrap().block_on(async {{\n let value = {{\n{code}\n}};\n println!(\"{{:?}}\", value);\n }});\n}}\n"
    )
}

fn artifact_path(root: &Path, path: &Path) -> Result<PathBuf> {
    if !path.starts_with("release") || !path.components().all(|p| matches!(p, Component::Normal(_))) {
        bail!("Ruta de biblioteca Eval inválida");
    }
    let absolute = root.join(path);
    let canonical = absolute.canonicalize().map_err(|_| {
        anyhow!("Artefacto Eval ausente: {}; ejecuta update y restart", path.display())
    })?;
    if canonical != absolute {
        bail!("Ruta de biblioteca Eval no verificada");
    }
    Ok(absolute)
}

fn artifacts() -> Result<(PathBuf, Artifacts)> {
    let root = env::var_os("MATTER_WA_BAILEYS_ROOT").ok_or_else(|| anyhow!("Eval Rust requiere el supervisor Matter"))?;
    let revision = env::var("MATTER_WA_BAILEYS_REVISION")?;
    let executable = env::current_exe()?;
    let parent = executable.parent().ok_or_else(|| anyhow!("Ruta del ejecutable Eval inválida"))?;
    // Recovery snapshots own their libraries; never read a candidate build's
    // artifacts while an older verified executable is running.
    let target = if parent.file_name().and_then(|name| name.to_str()) == Some(revision.as_str()) {
        parent.join("eval")
    } else {
        PathBuf::from(root).join("target/baileys-pilot")
    };
    let target = target.canonicalize().map_err(|_| anyhow!("Bibliotecas Eval de la versión activa no disponibles; ejecuta update y restart"))?;
    let stamp = fs::read_to_string(target.join("BASE_SHA")).map_err(|_| {
        anyhow!("Falta BASE_SHA de Eval para la revisión activa {revision}; inicia el supervisor actualizado con una compilación verificada")
    })?;
    if stamp.trim() != revision {
        bail!("Bibliotecas Eval no corresponden a la versión activa {revision}; activa la compilación verificada");
    }
    let load = |name: &str| -> Result<Artifacts> {
        let data = fs::read(target.join(name)).map_err(|_| anyhow!("Bibliotecas Eval no preparadas; ejecuta update y restart"))?;
        if data.len() > 65536 { bail!("Manifiesto Eval inválido"); }
        Ok(serde_json::from_slice(&data)?)
    };
    let core = load("EVAL_CORE.json")?;
    let mut sdk = load("EVAL_SDK.json")?;
    if sdk.sysroot != core.sysroot || !sdk.sysroot.is_absolute()
        || !sdk.sysroot.join("bin/rustc").is_file() {
        bail!("Toolchain Rust no disponible o incompatible");
    }
    let base = core.externs.get("matter_base").ok_or_else(|| anyhow!("Falta la biblioteca matter_base"))?;
    sdk.externs.insert("matter_base".into(), base.clone());
    sdk.native.extend(core.native);
    sdk.native.sort();
    sdk.native.dedup();
    for name in ["baileys_rs", "matter_baileys_rust", "matter_base", "prost", "tokio", "serde_json"] {
        if !sdk.externs.contains_key(name) { bail!("Falta biblioteca Eval: {name}"); }
    }
    Ok((target, sdk))
}


// JavaScript runs separately from Rust and has no access to the live SDK/socket.
const JS_WORKER: &str = include_str!("eval_js_worker.cjs");
const JS_AIRICH: &str = include_str!("eval_js_airich.cjs");
const JS_BOOTSTRAP: &str = r#"
set -eu
mkdir -p /work/node_modules/baileys/lib/Builders
printf '%s' "$1" > /work/worker.cjs
printf '%s' "$2" > /work/node_modules/baileys/lib/Builders/ai-rich.js
exec /usr/bin/node --max-old-space-size=96 --jitless --no-warnings /work/worker.cjs
"#;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Engine { Rust, JavaScript }

fn engine_command(code: &str, default_js: bool) -> (Engine, &str) {
    let default = if default_js { Engine::JavaScript } else { Engine::Rust };
    let mut parts = code.splitn(2, char::is_whitespace);
    match parts.next() {
        Some("js" | "javascript") => (Engine::JavaScript, parts.next().unwrap_or("").trim()),
        Some("rust") => (Engine::Rust, parts.next().unwrap_or("").trim()),
        Some("--default") => (default, parts.next().unwrap_or("").trim()),
        _ => (default, code),
    }
}


impl Engine {
    fn label(self) -> &'static str {
        match self {
            Self::Rust => "Rust nativo",
            Self::JavaScript => "JavaScript (Node.js)",
        }
    }
}

/// Report the requested engine even when authorization or startup fails.
pub fn command_engine(command: &str, default_js: bool) -> Option<&'static str> {
    if command.split_whitespace().next() != Some("=/>eval") {
        return None;
    }
    let code = command.strip_prefix("=/>eval")?.trim();
    if code == "engines" {
        return None;
    }
    Some(engine_command(code, default_js).0.label())
}

/// The engine is trusted routing metadata, not supplied by the evaluated code.
pub fn report_with_engine(engine: Option<&str>, body: &str) -> String {
    match engine {
        Some(label) => format!("Motor: {label}\n{body}"),
        None => body.to_owned(),
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct JsOutput {
    result: String,
    action: Option<Value>,
}

fn parse_js_output(output: &[u8]) -> Result<Evaluated> {
    let response: JsOutput = serde_json::from_slice(output)
        .map_err(|_| anyhow!("Resultado JavaScript inválido"))?;
    match response.action {
        None => Ok(Evaluated::Text(bounded(&response.result))),
        Some(mut action) => {
            let object = action.as_object_mut().ok_or_else(|| anyhow!("Acción JavaScript inválida"))?;
            if !matches!(object.get("kind").and_then(Value::as_str), Some("airich" | "sheet"))
                || object.contains_key("result") {
                bail!("Acción JavaScript no permitida");
            }
            object.insert("result".into(), Value::String(bounded(&response.result)));
            // The independent typed validator below checks every field again.
            serde_json::from_value::<Action>(action.clone())
                .map_err(|_| anyhow!("Acción JavaScript inválida"))?;
            Ok(Evaluated::Action(action))
        }
    }
}

// Only the exact HTML section family accepted by this adapter is forwarded.
// No arbitrary protobuf, bot metadata, URLs, recipients or trust declarations.
#[cfg(test)]
fn valid_airich_section(section: &Value) -> bool {
    rich_metadata::airich_html(section).is_some()
}

fn evaluate_js(code: &str, group: bool, progress: tokio::sync::mpsc::Sender<String>) -> Result<Evaluated> {
    if code.is_empty() || code.len() > 4000 || code.contains('\0') {
        bail!("Uso: =/>eval js <expresión o bloque JavaScript>");
    }
    if !Path::new("/usr/bin/node").is_file() {
        bail!("JavaScript no disponible: requiere Node.js del sistema en /usr/bin/node");
    }
    let _ = progress.try_send("Verificando aislamiento JavaScript".into());
    let mut child = Command::new("/usr/bin/timeout").env_clear().args([
        "--kill-after=1s", "8s", "/usr/bin/prlimit",
        "--cpu=5", "--nproc=64", "--nofile=64", "--fsize=1048576",
        "--as=3221225472", "--", "/usr/bin/bwrap", "--unshare-all",
        "--unshare-user", "--disable-userns", "--die-with-parent", "--new-session",
        "--clearenv", "--cap-drop", "ALL",
        "--ro-bind", "/usr/bin", "/usr/bin",
        "--ro-bind", "/usr/lib", "/usr/lib",
        "--ro-bind-try", "/usr/lib64", "/usr/lib64",
        "--ro-bind-try", "/usr/share/nodejs", "/usr/share/nodejs",
        "--symlink", "usr/bin", "/bin",
        "--symlink", "usr/lib", "/lib", "--symlink", "usr/lib64", "/lib64",
        "--proc", "/proc", "--dev", "/dev", "--size", "16777216", "--tmpfs", "/work",
        "--setenv", "PATH", "/usr/bin", "--setenv", "HOME", "/work",
        "--setenv", "TMPDIR", "/work", "--setenv", "LANG", "C",
        "--remount-ro", "/", "--chdir", "/work", "--", "/usr/bin/sh", "-c",
        JS_BOOTSTRAP, "matter-js", JS_WORKER, JS_AIRICH,
    ]).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped())
        .spawn().map_err(|_| anyhow!("Aislamiento JavaScript no disponible; no se ejecutó"))?;
    let _ = progress.try_send("Ejecutando JavaScript en aislamiento".into());
    let stderr = child.stderr.take().ok_or_else(|| anyhow!("JavaScript stderr no disponible"))?;
    let diagnostics = std::thread::spawn(move || {
        capture_output(stderr, 4096).map(|(data, _)| data).unwrap_or_default()
    });
    let result = (|| -> Result<(Vec<u8>, bool)> {
        let input = serde_json::to_vec(&json!({"code": code, "group": group}))?;
        child.stdin.take().ok_or_else(|| anyhow!("JavaScript stdin no disponible"))?.write_all(&input)?;
        Ok(capture_output(child.stdout.take().ok_or_else(|| anyhow!("JavaScript stdout no disponible"))?, 8192)?)
    })();
    if result.is_err() { let _ = child.kill(); }
    let status = child.wait()?;
    let stderr = diagnostics.join().unwrap_or_default();
    let (output, truncated) = result?;
    match status.code() {
        Some(0) if !truncated => parse_js_output(&output),
        Some(0) => bail!("Resultado JavaScript excede el límite"),
        Some(124 | 137) => bail!("Eval JavaScript agotó el tiempo de aislamiento"),
        _ => {
            // Never transmit raw sandbox diagnostics or host paths.
            let detail = String::from_utf8_lossy(&stderr);
            let cause = if detail.contains("Operation not permitted") || detail.contains("Permission denied") {
                "permisos o namespaces"
            } else if detail.contains("not found") || detail.contains("No such file") {
                "dependencia no disponible"
            } else {
                "error de JavaScript o aislamiento"
            };
            bail!("JavaScript no completado: {cause}; sin ejecución alternativa")
        }
    }
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase", deny_unknown_fields)]
enum Action {
    Airich { title: String, footer: String, section: Value, result: String },
    Html { title: String, footer: String, html: String },
    Sheet { title: String, tab: String, html: String, result: Option<String> },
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

// Keep the actual linker failure, not the long gcc command line. Rustc
// usually prints the actionable ld/collect2 diagnostic at the end.
fn compiler_diagnostic(value: &str) -> String {
    let lines: Vec<_> = value.lines().map(str::trim)
        .filter(|line| !line.is_empty() && line.len() <= 1200
            && !line.starts_with("= note:  \"")
            && !line.starts_with("= note: \""))
        .collect();
    let mut selected = Vec::new();
    let mut bytes = 0usize;
    for line in lines.iter().rev() {
        if line.starts_with("error: aborting due to") { continue; }
        if bytes + line.len() + 3 > 970 { continue; }
        selected.push(*line);
        bytes += line.len() + 3;
        if selected.len() >= 8 { break; }
    }
    selected.reverse();
    if selected.is_empty() {
        bounded(value)
    } else {
        bounded(&selected.join(" | "))
    }
}

// Drain bounded storage while retaining the tail of oversized diagnostics.
// Successful evaluated output must still obey its original byte limit.
fn capture_output(mut reader: impl Read, limit: usize) -> std::io::Result<(Vec<u8>, bool)> {
    let mut tail = Vec::with_capacity(limit);
    let mut chunk = [0u8; 4096];
    let mut truncated = false;
    loop {
        let n = reader.read(&mut chunk)?;
        if n == 0 { break; }
        tail.extend_from_slice(&chunk[..n]);
        if tail.len() > limit {
            truncated = true;
            let excess = tail.len() - limit;
            tail.drain(..excess);
        }
    }
    Ok((tail, truncated))
}

fn valid(value: &str, max: usize) -> bool {
    !value.is_empty() && value.len() <= max
        && !value.chars().any(|c| c.is_control() && c != '\n')
}

// Debian's /usr/bin/cc often resolves through /etc/alternatives, which
// is intentionally not mounted. Select the actual executable from the
// already read-only system binary tree; never use caller-controlled PATH.
fn system_linker() -> Result<PathBuf> {
    let path = Path::new("/usr/bin/cc").canonicalize()
        .map_err(|_| anyhow!("Enlazador del sistema no disponible: /usr/bin/cc"))?;
    if !path.starts_with("/usr/bin") || !path.is_file() {
        bail!("Enlazador del sistema fuera del árbol permitido");
    }
    Ok(path)
}

// Both compilation and execution happen inside the same mandatory OS boundary.
// Only compiler/runtime libraries and verified build artifacts are read-only.
fn evaluate(code: &str, group: bool, progress: tokio::sync::mpsc::Sender<String>) -> Result<Evaluated> {
    if code.is_empty() || code.len() > 4000 || code.contains('\0') {
        bail!("Uso: =/>eval <expresión o bloque Rust>");
    }
    let _ = progress.try_send("Verificando bibliotecas Rust de la revision activa".into());
    let (target, libs) = artifacts()?;
    let deps = artifact_path(&target, Path::new("release/deps"))?;
    let linker = system_linker()?;
    let mut cmd = Command::new("/usr/bin/timeout");
    cmd.env_clear().args([
        "--kill-after=1s", "35s", "/usr/bin/prlimit",
        "--cpu=25", "--nproc=256", "--nofile=128", "--fsize=134217728",
        "--as=3221225472", "--", "/usr/bin/bwrap", "--unshare-all",
        "--unshare-user", "--disable-userns", "--die-with-parent", "--new-session", "--clearenv",
        "--cap-drop", "ALL", "--ro-bind", "/usr/bin", "/usr/bin",
        "--ro-bind", "/usr/lib", "/usr/lib", "--ro-bind-try", "/usr/lib64", "/usr/lib64",
        "--ro-bind-try", "/usr/libexec", "/usr/libexec",
        "--symlink", "usr/bin", "/bin",
        "--symlink", "usr/lib", "/lib", "--symlink", "usr/lib64", "/lib64",
        "--proc", "/proc", "--dev", "/dev", "--size", "268435456", "--tmpfs", "/work",
        "--setenv", "PATH", "/usr/bin", "--setenv", "HOME", "/work",
        "--setenv", "TMPDIR", "/work", "--setenv", "LANG", "C",
        "--ro-bind",
    ]).arg(&libs.sysroot).arg("/toolchain")
      .arg("--ro-bind").arg(deps).arg("/deps");
    // The compiler and its linker still run inside the sandbox.
    let mut compiler_args = vec!["-C".to_owned(), format!("linker={}", linker.display())];
    for name in ["baileys_rs", "matter_baileys_rust", "matter_base", "prost", "tokio", "serde_json"] {
        let path = artifact_path(&target, &libs.externs[name])?;
        let dest = format!("/extern/lib{name}.rlib");
        cmd.arg("--ro-bind").arg(path).arg(&dest);
        compiler_args.extend(["--extern".to_owned(), format!("{name}={dest}")]);
    }
    for (i, path) in libs.native.iter().enumerate() {
        let path = artifact_path(&target, path)?;
        let dest = format!("/native/{i}");
        cmd.arg("--ro-bind").arg(path).arg(&dest);
        compiler_args.extend(["-L".to_owned(), format!("native={dest}")]);
    }
    let _ = progress.try_send("Compilando y ejecutando Rust en aislamiento".into());
    let mut child = cmd.args(["--remount-ro", "/", "--chdir", "/work", "--", "/usr/bin/sh", "-c", WORKER, "matter-eval"])
        .args(compiler_args).stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped())
        .spawn().map_err(|_| anyhow!("No se pudo iniciar el aislamiento Rust (timeout/prlimit/bubblewrap)"))?;
    let stderr = child.stderr.take().ok_or_else(|| anyhow!("Eval stderr no disponible"))?;
    let diagnostics = std::thread::spawn(move || {
        capture_output(stderr, 4096).map(|(data, _)| data).unwrap_or_default()
    });
    let result = (|| -> Result<(Vec<u8>, bool)> {
        child.stdin.take().ok_or_else(|| anyhow!("Eval stdin no disponible"))?
            .write_all(source(code, group).as_bytes())?;
        Ok(capture_output(child.stdout.take().ok_or_else(|| anyhow!("Eval stdout no disponible"))?, 8192)?)
    })();
    if result.is_err() { let _ = child.kill(); }
    let status = child.wait()?;
    let stderr = diagnostics.join().unwrap_or_default();
    let (output, truncated) = result?;
    let output = String::from_utf8_lossy(&output);
    match status.code() {
        Some(0) if truncated => bail!("Resultado Rust excede el límite"),
        Some(0) => {}
        Some(71) => bail!("Compilación Rust: {}", compiler_diagnostic(&output)),
        Some(72) => bail!("Ejecución Rust fallida o agotó el tiempo: {}", bounded(&output)),
        Some(124 | 137) => bail!("Eval Rust agotó el tiempo de aislamiento"),
        _ => {
            let detail = String::from_utf8_lossy(&stderr);
            let cause = if detail.contains("Operation not permitted") || detail.contains("Permission denied") {
                "namespaces o permisos del kernel"
            } else if detail.contains("No such file") || detail.contains("not found") {
                "dependencia del aislamiento ausente"
            } else if detail.contains("Unknown option") || detail.contains("unrecognized option") {
                "opción de aislamiento incompatible con la versión instalada"
            } else if detail.contains("user namespace") || detail.contains("userns") {
                "namespace de usuario no disponible"
            } else if detail.contains("prlimit:") {
                "límites de recursos no disponibles"
            } else {
                "preflight de bubblewrap/prlimit"
            };
            // Only bounded typed diagnostics leave this function; no raw
            // sandbox stderr or untrusted paths are sent to the chat.
            eprintln!("MATTER_EVAL_SANDBOX_FAILED={cause}; code={:?}", status.code());
            bail!("Aislamiento Rust no disponible: {cause}; no se ejecutó fuera del sandbox");
        }
    }
    let output = output.trim();
    if let Some(value) = output.strip_prefix("MATTER_ACTION_V1:") {
        return Ok(Evaluated::Action(serde_json::from_str(value).map_err(|_| anyhow!("Acción SDK Rust no válida"))?));
    }
    Ok(Evaluated::Text(bounded(output)))
}

pub async fn run(messages: &MessagesSocket, chat: &str, original: &WaMessage, code: &str,
    html_enabled: bool, buttons_enabled: bool, progress: tokio::sync::mpsc::Sender<String>, default_js: bool) -> Result<Outcome> {
    if code == "engines" {
        let js = if Path::new("/usr/bin/node").is_file() { "Node.js presente; aislamiento por comprobar" } else { "Node.js no instalado en /usr/bin/node" };
        let default = if default_js { Engine::JavaScript } else { Engine::Rust }.label();
        return Ok(Outcome { report: format!("Motor predeterminado: {default}\nJavaScript: {js}\nUso: =/>eval rust <código> | =/>eval js <código>\nAIRich: adaptador local limitado; no SDK JS completo"), sent: None });
    }
    let (engine, code) = engine_command(code, default_js);
    if code.is_empty() {
        let report = match engine {
            Engine::Rust => "Uso: =/>eval <Rust>\nEjemplo: =/>eval api::help()\nAlternativa: =/>eval js <JavaScript>\nMotores: =/>eval engines\nResponde a un mensaje con código usando =/>eval, =/>eval rust o =/>eval js\nÁmbito: chat actual; aislamiento requerido",
            Engine::JavaScript => "Uso: =/>eval js <expresión o bloque>\nEjemplo: =/>eval js 2+2\nO responde a un mensaje con código usando =/>eval js\nAIRich: adaptador local de sección HTML; sin socket real",
        };
        return Ok(Outcome { report: report.into(), sent: None });
    }
    let code = code.to_owned();
    let group = chat.ends_with("@g.us");
    let worker_progress = progress.clone();
    let result = tokio::task::spawn_blocking(move || match engine {
        Engine::Rust => evaluate(&code, group, worker_progress),
        Engine::JavaScript => evaluate_js(&code, group, worker_progress),
    }).await.map_err(|_| anyhow!("Worker Eval no disponible"))??;
    let _ = progress.try_send(match engine {
        Engine::Rust => "Evaluacion Rust terminada; validando resultado",
        Engine::JavaScript => "Evaluacion JavaScript terminada; validando resultado",
    }.into());
    let action = match result {
        Evaluated::Text(text) => return Ok(Outcome {
            report: format!("Estado: Completado\nResultado: {text}"), sent: None,
        }),
        Evaluated::Action(value) => serde_json::from_value::<Action>(value)
            .map_err(|_| anyhow!("Acción SDK no válida"))?,
    };
    let creds = messages.socket.creds().await;
    let opts = MessageGenerationOptions {
        user_jid: creds.me.as_ref().map(|m| m.id.clone()),
        quoted: Some(Box::new(original.clone())),
        ..Default::default()
    };
    let mut js_return = None;
    let (sent, family) = match action {
        Action::Airich { title, footer, section, result } => {
            let _ = progress.try_send("Validando acción AIRich recibida de JavaScript".into());
            if !html_enabled {
                bail!("AIRich: envío HTML deshabilitado en el proveedor activo");
            }
            if !valid(&title,128) || !valid(&footer,128) || result.len() > 1003 {
                bail!("AIRich: título, pie o retorno inválido");
            }
            let html = rich_metadata::airich_html(&section)
                .ok_or_else(|| anyhow!("AIRich: sección HTML inválida o fuera del límite"))?;
            let builder = rich_metadata::html_builder_with_text_control(&title, &footer, html)
                .bot_jid(opts.user_jid.clone().ok_or_else(|| anyhow!("Identidad del bot no disponible"))?);
            if !rich_metadata::within_budget(&builder) { bail!("Presupuesto Rich excedido"); }
            let raw = rich_metadata::aura_presentation_message(&builder)
                .ok_or_else(|| anyhow!("AIRich: serialización del perfil Aura rechazada"))?;
            let _ = progress.try_send(format!("AIRich: HTML validado ({} bytes); enviando por SDK Rust", html.len()));
            let sent = tokio::time::timeout(Duration::from_secs(20),
                messages.send_message(chat, AnyMessageContent::Raw(raw), opts)).await
                .map_err(|_| anyhow!("AIRich: tiempo de envío SDK agotado (20s); entrega desconocida"))?
                .map_err(|_| anyhow!("SDK Rust rechazó AIRich"))?;
            let _ = progress.try_send("AIRich: SDK devolvió mensaje; ACK y render pendientes".into());
            js_return = Some(result);
            (sent, "HTML_TEST")
        }
        Action::Html { title, footer, html } => {
            if !html_enabled || !valid(&title,128) || !valid(&footer,128) || !valid(&html,rich_metadata::eval_html_limit()) {
                bail!("HTML deshabilitado o parámetros no válidos");
            }
            let builder = rich_metadata::html_builder(&title, &footer, &html, None)
                .bot_jid(opts.user_jid.clone().ok_or_else(|| anyhow!("Identidad del bot no disponible"))?);
            if !rich_metadata::within_budget(&builder) { bail!("Presupuesto Rich excedido"); }
            let sent = tokio::time::timeout(Duration::from_secs(20),
                messages.send_message(chat, AnyMessageContent::Raw(rich_metadata::aura_presentation_message(&builder).ok_or_else(|| anyhow!("Invalid Aura presentation payload"))?), opts)).await?
                .map_err(|_| anyhow!("SDK rechazó HTML"))?;
            (sent, "HTML_TEST")
        }
        Action::Native { title, footer, html, url, disclaimer } => {
            if !html_enabled || !valid(&title,128) || !valid(&footer,128) || !valid(&html,rich_metadata::eval_html_limit())
                || !valid(&url,256) || !url.starts_with("https://") || url.chars().any(char::is_whitespace)
                || disclaimer.len()>128 || disclaimer.chars().any(char::is_control) {
                bail!("HTML nativo deshabilitado o parámetros no válidos");
            }
            let builder = rich_metadata::html_builder(&title, &footer, &html, Some(&url))
                .disclaimer(disclaimer)
                .bot_jid(opts.user_jid.clone().ok_or_else(|| anyhow!("Identidad del bot no disponible"))?);
            if !rich_metadata::within_budget(&builder) { bail!("Presupuesto Rich excedido"); }
            let sent = tokio::time::timeout(Duration::from_secs(20),
                messages.send_message(chat, AnyMessageContent::Raw(rich_metadata::aura_presentation_message(&builder).ok_or_else(|| anyhow!("Invalid Aura presentation payload"))?), opts)).await?
                .map_err(|_| anyhow!("SDK rechazó HTML nativo"))?;
            (sent, "HTML_NATIVE")
        }
        Action::Sheet { title, tab, html, result } => {
            if !html_enabled || !valid(&title,128) || !valid(&tab,128)
                || !valid(&html,rich_metadata::eval_html_limit())
                || result.as_ref().is_some_and(|value| value.len() > 1003) {
                bail!("Embedded Screen deshabilitado o parámetros no válidos");
            }
            let jid = opts.user_jid.as_deref()
                .ok_or_else(|| anyhow!("Identidad del bot no disponible"))?;
            let payload = rich_metadata::embedded_sheet_message(&title, &tab, &html, jid)
                .ok_or_else(|| anyhow!("Embedded Screen: serialización rechazada"))?;
            let _ = progress.try_send("Embedded Screen: hoja validada; enviando mediante SDK Rust".into());
            let sent = tokio::time::timeout(Duration::from_secs(20),
                messages.send_message(chat, AnyMessageContent::Raw(payload), opts)).await?
                .map_err(|_| anyhow!("SDK rechazó Embedded Screen"))?;
            js_return = result;
            (sent, "HTML_SHEET")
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
    let mut report = "Estado: SDK aceptó el envío\nResultado: ACK y visualización sin verificar".to_owned();
    if family == "HTML_SHEET" {
        report.push_str("\nFormato: Embedded Screen (HTML_SHEET)");
    }
    if let Some(value) = js_return {
        report.push_str(&format!("\nRetorno JavaScript: {value}"));
    }
    Ok(Outcome { report, sent: Some((sent, family)) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn report_engine_is_selected_from_command_not_result() {
        assert_eq!(command_engine("=/>eval", false), Some("Rust nativo"));
        assert_eq!(command_engine("=/>eval rust 2+2", false), Some("Rust nativo"));
        assert_eq!(command_engine("=/>eval js\nreturn 4;", false), Some("JavaScript (Node.js)"));
        assert_eq!(command_engine("=/>eval javascript", false), Some("JavaScript (Node.js)"));
        assert_eq!(command_engine("=/>eval engines", false), None);
        assert_eq!(command_engine("=/>exec cargo tree", false), None);
        assert_eq!(report_with_engine(Some("JavaScript (Node.js)"), "Estado: Error"),
            "Motor: JavaScript (Node.js)\nEstado: Error");
        assert_eq!(report_with_engine(None, "Estado: Error"), "Estado: Error");
    }

    #[test]
    fn javascript_engine_and_exact_section_are_bounded() {
        assert_eq!(engine_command("2+2", false), (Engine::Rust, "2+2"));
        assert_eq!(engine_command("2+2", true), (Engine::JavaScript, "2+2"));
        assert_eq!(engine_command("rust 2+2", true), (Engine::Rust, "2+2"));
        assert_eq!(engine_command("--default rust value", true), (Engine::JavaScript, "rust value"));
        assert_eq!(command_engine("=/>eval", true), Some("JavaScript (Node.js)"));
        assert_eq!(engine_command("rust 2+2", false), (Engine::Rust, "2+2"));
        assert_eq!(engine_command("js\nreturn 4;", false), (Engine::JavaScript, "return 4;"));
        assert_eq!(engine_command("javascript 2+2", false), (Engine::JavaScript, "2+2"));
        let section = json!({"view_model":{"__typename":"GenAISingleLayoutViewModel",
            "primitive":{"__typename":"FOAHtmlPrimitiveDemoDONOTUSE","trusted_sources":[],"payload":"<p>Hola</p>"}}});
        assert!(valid_airich_section(&section));
        let mut bad = section.clone();
        bad["view_model"]["primitive"]["trusted_sources"] = json!(["untrusted"]);
        assert!(!valid_airich_section(&bad));
        assert!(parse_js_output(br#"{"result":"4"}"#).is_ok());
        assert!(parse_js_output(br#"{"result":"x","action":{"kind":"shell"}}"#).is_err());
        let output = json!({"result":"AIRich enviado","action":{"kind":"airich","title":"Test","footer":"Eval","section":section}});
        assert!(matches!(parse_js_output(&serde_json::to_vec(&output).unwrap()).unwrap(), Evaluated::Action(_)));
    }

    #[test]
    fn native_source_uses_rust_and_preserves_expression() {
        let generated = source("2 + 2", true);
        assert!(generated.contains("pub const IS_GROUP: bool = true"));
        assert!(generated.contains("2 + 2"));
        assert!(generated.contains("block_on(async"));
        assert!(generated.contains("api::selector"));
    }

    #[test]
    fn linker_diagnostic_keeps_cause_after_long_command() {
        let diagnostic = format!("error: linking with gcc failed\n  = note: \"{}\"\n  = note: /usr/bin/ld: cannot find -lfixture\ncollect2: error: ld returned 1 exit status\nerror: aborting due to 1 previous error", "x".repeat(12000));
        let (output, truncated) = capture_output(diagnostic.as_bytes(), 8192).unwrap();
        assert!(truncated);
        let report = compiler_diagnostic(&String::from_utf8_lossy(&output));
        assert!(report.contains("cannot find -lfixture"));
        assert!(report.contains("collect2"));
        assert!(report.len() <= 1000);
    }

    #[test]
    fn system_linker_resolves_to_existing_system_binary_when_available() {
        if Path::new("/usr/bin/cc").is_file() {
            let path = system_linker().unwrap();
            assert!(path.starts_with("/usr/bin"));
            assert!(path.is_file());
            assert_eq!(path.canonicalize().unwrap(), path);
        }
    }

    #[test]
    fn artifact_paths_reject_traversal() {
        assert!(artifact_path(Path::new("/missing"), Path::new("release/../secret")).is_err());
        assert!(artifact_path(Path::new("/missing"), Path::new("/etc/passwd")).is_err());
    }

    #[test]
    fn validates_action_boundary() {
        assert!(serde_json::from_value::<Action>(json!({"kind":"html","title":"a","footer":"b","html":"c"})).is_ok());
        assert!(serde_json::from_value::<Action>(json!({"kind":"html","title":"a","footer":"b","html":"c","target":"other"})).is_err());
        assert!(serde_json::from_value::<Action>(json!({"kind":"shell","command":"id"})).is_err());
        assert!(serde_json::from_value::<Action>(json!({"kind":"sheet","title":"a","tab":"b","html":"<p>test</p>"})).is_ok());
        assert!(serde_json::from_value::<Action>(json!({"kind":"sheet","title":"a","tab":"b","html":"c","botJid":"foreign@bot"})).is_err());
        assert!(parse_js_output(br#"{"result":"ok","action":{"kind":"sheet","title":"a","tab":"b","html":"c"}}"#).is_ok());
        assert!(parse_js_output(br#"{"result":"ok","action":{"kind":"sheet","title":"a","tab":"b","html":"c","verificationMetadata":{}}}"#).is_err());
        assert!(!valid("a\0b", 100));
        assert!(bounded(&"🌸".repeat(600)).len() <= 1003);
    }
}
