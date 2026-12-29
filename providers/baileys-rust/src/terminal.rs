//! Fail-closed developer diagnostics. No arbitrary host shell.
//! Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
use anyhow::{anyhow, bail, Result};

pub const EXEC_EVENT_LIMIT: usize = 4096;

pub fn is_exec(command: Option<&str>) -> bool {
    command == Some("=/>exec")
}

fn operation(args: &[String]) -> Option<&'static str> {
    let words: Vec<_> = args.iter().map(String::as_str).collect();
    match words.as_slice() {
        ["cargo", "fetch"] => Some("fetch"),
        ["cargo", "test"] => Some("test"),
        ["cargo", "check"] => Some("check"),
        ["cargo", "build"] => Some("build"),
        ["cargo", "clippy"] => Some("clippy"),
        ["cargo", "tree"] => Some("tree"),
        ["cargo", "fmt", "--check"] => Some("fmt"),
        _ => None,
    }
}

pub fn run(args: &[String], progress: tokio::sync::mpsc::Sender<String>) -> Result<String> {
    if args.is_empty() {
        return Ok("Uso: =/>exec cargo <fetch|test|check|build|clippy|tree>\nFormato: =/>exec cargo fmt --check\nDependencias: solo las fijadas en Cargo.lock\nÁmbito: copia aislada de Base-Matter; solo owners globales".into());
    }
    let op = operation(args).ok_or_else(|| anyhow!("Orden no permitida; consulta =/>exec"))?;
    isolated(op, progress)
}

#[cfg(target_os = "linux")]
fn isolated(op: &'static str, progress: tokio::sync::mpsc::Sender<String>) -> Result<String> {
    use std::{
        env, fs,
        io::{BufRead, BufReader},
        os::unix::fs::MetadataExt,
        path::PathBuf,
        process::{Command, Stdio},
    };

    let uid = fs::metadata("/proc/self")?.uid();
    if uid == 0 || env::var("MATTER_WA_BAILEYS_MAINTENANCE").as_deref() != Ok("1") {
        bail!("Exec exige un supervisor Matter sin root");
    }
    let root = PathBuf::from(env::var_os("MATTER_WA_BAILEYS_ROOT").ok_or_else(|| anyhow!("Supervisor requerido"))?);
    let revision = env::var("MATTER_WA_BAILEYS_REVISION")?;
    if revision.len() != 40 || !revision.bytes().all(|b| b.is_ascii_hexdigit())
        || !root.is_absolute() || fs::canonicalize(&root)? != root {
        bail!("Ruta o revisión no verificada");
    }
    let executable = env::current_exe()?;
    let snapshot = executable.parent().ok_or_else(|| anyhow!("Snapshot no disponible"))?;
    if snapshot.file_name().and_then(|s| s.to_str()) != Some(revision.as_str()) {
        bail!("Exec requiere un snapshot verificado de la versión activa");
    }
    let runtime = format!("/run/user/{uid}");
    let bus = format!("unix:path={runtime}/bus");
    // Aggregate cgroup limits must be effective, not merely requested.
    // The embedded worker checks the actual kernel values and NoNewPrivs.
    let _ = progress.try_send("Verificando servicio aislado y límites".into());
    let mut child = Command::new("/usr/bin/systemd-run")
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .env("XDG_RUNTIME_DIR", runtime)
        .env("DBUS_SESSION_BUS_ADDRESS", bus)
        .args([
            "--user", "--wait", "--pipe", "--collect", "--quiet", "--service-type=exec",
            "--property=NoNewPrivileges=yes", "--property=MemoryMax=1536M",
            "--property=MemorySwapMax=0", "--property=TasksMax=64",
            "--property=CPUQuota=75%", "--property=RuntimeMaxSec=300s",
            "--property=TimeoutStopSec=5s", "--property=KillMode=control-group",
            "--property=Nice=10", "--property=UMask=0077",
            "--property=LimitNOFILE=256", "--property=LimitFSIZE=536870912",
            "--property=LimitCORE=0",
            "/usr/bin/env", "-i", "/usr/bin/python3", "-I", "-c",
            include_str!("exec_worker.py"),
        ])
        .arg(&root).arg(&revision).arg(snapshot).arg(op)
        .stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null())
        .spawn().map_err(|_| anyhow!("Aislamiento Exec no disponible; no se ejecutó"))?;
    let mut omitted = 0usize;
    let mut cargo_exit: Option<i32> = None;
    let mut test_totals: Option<[u64; 6]> = None;
    let mut accepted_events = 0usize;
    if let Some(stdout) = child.stdout.take() {
        for line in BufReader::new(stdout).lines().map_while(std::result::Result::ok) {
            if let Some(value) = line.strip_prefix("MATTER_EXEC_CARGO_EXIT=") {
                cargo_exit = value.parse::<i32>().ok().filter(|code| *code != 0 && (-255..=255).contains(code));
            } else if let Some(value) = line.strip_prefix("MATTER_EXEC_TEST_TOTALS=") {
                if op == "test" {
                    test_totals = value.split(',').map(str::parse::<u64>)
                        .collect::<std::result::Result<Vec<_>, _>>().ok()
                        .and_then(|values| <[u64; 6]>::try_from(values).ok())
                        .filter(|values| values.iter().all(|n| *n <= 100_000_000));
                }
            } else if let Some(event) = line.strip_prefix("MATTER_EXEC_EVENT=") {
                if event.len() <= 160 && event.chars().all(|c| c.is_ascii() && !c.is_control()) {
                    if accepted_events >= EXEC_EVENT_LIMIT || progress.try_send(event.to_owned()).is_err() {
                        omitted += 1;
                    } else {
                        accepted_events += 1;
                    }
                }
            }
        }
    }
    let status = child.wait()?;
    let label = if op == "fmt" { "fmt --check" } else { op };
    let summary = if omitted == 0 { String::new() } else {
        format!("\nEventos adicionales no transmitidos: {omitted}")
    };
    let test_detail = if op == "test" {
        match test_totals {
            Some([suites, passed, failed, ignored, measured, filtered]) =>
                format!("\nSuites finalizadas: {suites}\nPruebas aprobadas: {passed}\nPruebas fallidas: {failed}\nPruebas ignoradas: {ignored}\nPruebas medidas: {measured}\nPruebas filtradas: {filtered}"),
            None => "\nResumen de pruebas: no disponible".to_owned(),
        }
    } else { String::new() };
    let cargo_detail = cargo_exit.map(|code| format!("\nCódigo de salida Cargo/sandbox: {code}")).unwrap_or_default();
    match status.code() {
        Some(0) => Ok(format!(
            "Estado: Completado\nComando: cargo {label}\nÁmbito: aislado; sin privilegios\nRegistro privado: target/matter-exec-private/last.log{test_detail}{summary}"
        )),
        Some(65) => bail!("Exec bloqueado: límites cgroup o sandbox no verificados"),
        Some(66) => bail!("Exec bloqueado: snapshot, cache o revisión no verificados"),
        Some(67) => bail!("Faltan dependencias fijadas; usa =/>exec cargo fetch"),
        Some(68) => bail!("Exec ocupado; no se inició otro trabajo"),
        Some(70) => bail!("Snapshot o revisión activa no coinciden"),
        Some(71) => bail!("Toolchain Rust del snapshot no verificado"),
        Some(72) => bail!("Cache privada o permisos de target no verificados; target no debe permitir escritura de grupo u otros"),
        Some(73) => bail!("Cargo.lock ausente, inválido o dependencias no fijadas"),
        Some(74) => bail!("Archivo de la revisión no disponible o supera el límite de 64 MiB"),
        Some(75) => bail!("Enlazador C o archivador no disponible o no funciona dentro del sandbox; consulta el registro privado: target/matter-exec-private/last.log"),
        Some(code @ (69 | 76 | 77 | 78 | 79 | 80 | 81)) => {
            let cause = match code {
                76 => "Enlazador C no encontrado",
                77 => "Fallo del enlazador o biblioteca de sistema",
                78 => "Espacio de trabajo aislado agotado",
                79 => "Error de compilación Rust",
                80 => "Pruebas fallidas",
                81 => "Dependencia no disponible o integridad fallida",
                _ => "Cargo no completado",
            };
            bail!("{cause}{cargo_detail}{test_detail}\nRegistro privado: target/matter-exec-private/last.log{summary}")
        }
        _ => bail!("Exec no completado: aislamiento no disponible, error o límite alcanzado; sin ejecución alternativa{test_detail}{summary}"),
    }
}

#[cfg(not(target_os = "linux"))]
fn isolated(_: &'static str, _: tokio::sync::mpsc::Sender<String>) -> Result<String> {
    bail!("Exec requiere Linux con aislamiento verificado")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn op(words: &[&str]) -> Option<&'static str> {
        operation(&words.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>())
    }

    #[test]
    fn only_explicit_cargo_operations() {
        assert!(is_exec(Some("=/>exec")));
        for removed in ["=/>r", "=/>terminal", "=/>console", "=/>eval"] {
            assert!(!is_exec(Some(removed)));
        }
        for command in ["fetch", "test", "check", "build", "clippy", "tree"] {
            assert_eq!(op(&["cargo", command]), Some(command));
        }
        assert_eq!(op(&["cargo", "fmt", "--check"]), Some("fmt"));
        for denied in [
            &["sudo", "cargo", "test"][..], &["su"][..], &["doas"][..],
            &["kill", "1"][..], &["pkill", "node"][..], &["systemctl", "stop", "bot"][..],
            &["pm2", "stop", "all"][..], &["rm", "-rf", "/"][..],
            &["cargo", "clean"][..], &["cargo", "remove", "serde"][..],
            &["cargo", "uninstall", "tool"][..], &["cargo", "install", "tool"][..],
            &["cargo", "add", "serde"][..], &["apt", "install", "foo"][..],
            &["cargo", "test", "--config", "x"][..], &["sh", "-c", "id"][..],
            &["cargo", "test;"][..], &["cargo", "fetch", "--manifest-path", "/tmp/x"][..],
        ] {
            assert_eq!(op(denied), None);
        }
    }
}
