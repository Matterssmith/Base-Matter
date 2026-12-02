//! Fixed developer terminal diagnostics, never arbitrary remote shell.
//! Créditos: Hecho por Lournyx Matterssmith [Lou-Nyx].
use anyhow::{anyhow, bail, Result};
use std::{env, fs, path::PathBuf, process::{Command, Stdio}};

pub fn is_alias(command: Option<&str>) -> bool {
    matches!(command, Some("=/>r" | "=/>exec" | "=/>terminal" | "=/>console"))
}

fn permitted(args: &[String]) -> bool {
    args.len() == 2 && args[0] == "cargo" && args[1] == "test"
}

fn fixed(program: &str, root: &std::path::Path) -> Command {
    let mut cmd = Command::new(program);
    cmd.current_dir(root).env_clear();
    for name in ["HOME", "PATH", "LANG", "CARGO_HOME", "RUSTUP_HOME"] {
        if let Some(value) = env::var_os(name) { cmd.env(name, value); }
    }
    cmd.env("GIT_TERMINAL_PROMPT", "0")
        .stdin(Stdio::null()).stderr(Stdio::null());
    cmd
}

pub fn run(args: &[String]) -> Result<String> {
    if args.is_empty() {
        return Ok("Uso: =/>r cargo test\nAlias: console, exec, terminal\nÁmbito: diagnóstico Cargo de Base-Matter; sin shell libre".into());
    }
    if !permitted(args) {
        bail!("Orden no permitida; uso: =/>r cargo test");
    }
    let root = PathBuf::from(env::var_os("MATTER_WA_BAILEYS_ROOT").ok_or_else(|| anyhow!("Supervisor requerido"))?);
    let revision = env::var("MATTER_WA_BAILEYS_REVISION")?;
    if revision.len() != 40 || !revision.bytes().all(|b| b.is_ascii_hexdigit()) ||
        !root.is_absolute() || fs::canonicalize(&root)? != root {
        bail!("Ruta o revisión no verificada");
    }
    let head = fixed("git", &root).args(["rev-parse", "HEAD"]).output()?;
    if !head.status.success() || String::from_utf8_lossy(&head.stdout).trim() != revision ||
        !fixed("git", &root).args(["diff", "--quiet", "HEAD", "--"]).status()?.success() {
        bail!("Checkout distinto de la versión activa o modificado; activa primero la versión verificada");
    }
    let helper = root.join("scripts/matter-cargo-log.py");
    if !fs::symlink_metadata(&helper)?.is_file() { bail!("Registro Cargo no verificado"); }
    let target = root.join("target/baileys-pilot");
    for path in [root.join("target"), target.clone()] {
        if fs::symlink_metadata(path)?.file_type().is_symlink() { bail!("Directorio Cargo no verificado"); }
    }
    // Fixed arguments and offline/locked Cargo. Logs remain on the host.
    let status = fixed("/usr/bin/timeout", &root)
        .args(["--kill-after=5s", "60s", "python3"]).arg(helper)
        .args(["test", "--locked", "--offline", "--manifest-path"]).arg(root.join("Cargo.toml"))
        .arg("--target-dir").arg(target)
        .stdout(Stdio::null()).status()?;
    if !status.success() {
        bail!("cargo test no completado (código {}); registro privado: target/baileys-logs/baileys-build.log", status.code().unwrap_or(-1));
    }
    Ok("Estado: Completado\nComando: cargo test --locked --offline\nResultado: pruebas aprobadas\nRegistro privado: target/baileys-logs/baileys-build.log".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_fixed_cargo_test() {
        for alias in ["=/>r", "=/>exec", "=/>terminal", "=/>console"] { assert!(is_alias(Some(alias))); }
        assert!(!is_alias(Some("=/>eval")));
        assert!(permitted(&["cargo".into(), "test".into()]));
        assert!(!permitted(&["cargo".into(), "test".into(), "--config".into()]));
        assert!(!permitted(&["sh".into(), "-c".into()]));
    }
}
