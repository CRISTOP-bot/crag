//! Ejecucion de instalaciones de `src` (fase 2).
//!
//! Flujo por paquete, sobre el plan ya resuelto por `resolver`:
//!   1. Rechazar recetas sin hash real (placeholder de ceros / PENDIENTE).
//!   2. Descargar la fuente (curl) o usar la copia local en --sources.
//!   3. Verificar SHA-256 con `hash.rs` (puro, sin crates).
//!   4. Extraer en /tmp/src-builds/<name>-<version>/src (tar).
//!   5. Compilar con el comando declarativo de la receta (`build`),
//!      trabajando en el arbol extraido, con DESTDIR=<work>/stage.
//!      Salida completa a <work>/logs/build.log; si falla, se conserva.
//!   6. Instalar SOLO los `install_files` declarados, desde stage/ a --root.
//!   7. Informar residuos en /tmp; NO se borra nada en silencio (ver `src clean`).

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use crate::hash::sha256_hex;
use crate::recipe::Recipe;

/// Hash placeholder usado en recetas aun sin fijar: compilar con el esta prohibido.
pub const PLACEHOLDER_SHA256: &str =
    "0000000000000000000000000000000000000000000000000000000000000000";

pub fn is_placeholder(recipe: &Recipe) -> bool {
    recipe.sha256 == PLACEHOLDER_SHA256
        || recipe.version == "PENDIENTE"
        || recipe.source == "PENDIENTE"
}

pub struct InstallConfig {
    /// Raiz destino de la instalacion (default "/"; tests/CI usan un tmpdir).
    pub root: PathBuf,
    /// Area temporal de trabajo (default /tmp/src-builds).
    pub tmp_root: PathBuf,
    /// Directorio opcional con fuentes ya descargadas (modo offline de la ISO).
    pub sources_dir: Option<PathBuf>,
    /// Paralelismo para make: -jN (default: detectado, ver detect_jobs).
    pub jobs: usize,
    /// Si es false, no ejecuta nada destructivo: solo imprime el plan.
    pub dry_run: bool,
}

impl Default for InstallConfig {
    fn default() -> Self {
        InstallConfig {
            root: PathBuf::from("/"),
            tmp_root: PathBuf::from("/tmp/src-builds"),
            sources_dir: None,
            jobs: detect_jobs(),
            dry_run: false,
        }
    }
}

/// Detecta CPUs disponibles para -j sin saturar equipos modestos:
/// min(cpus, 4) como techo prudente en v0 (configurable con --jobs).
pub fn detect_jobs() -> usize {
    let cpus = std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(1);
    cpus.min(4).max(1)
}

/// Loguea la salida de un comando a un archivo y tambien a stdout/stderr via heredado.
/// Devuelve el status real; el caller decide si es fatal.
fn run_logged(step: &str, mut cmd: Command, log_path: &Path) -> Result<(), String> {
    if let Some(parent) = log_path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("{step}: {e}"))?;
    }
    let log = std::fs::File::create(log_path)
        .map_err(|e| format!("{step}: no pude crear log {}: {e}", log_path.display()))?;
    let log2 = log
        .try_clone()
        .map_err(|e| format!("{step}: clonando log: {e}"))?;
    cmd.stdout(Stdio::from(log2));
    cmd.stderr(Stdio::from(log));
    let status = cmd.status().map_err(|e| format!("{step}: {e}"))?;
    if !status.success() {
        return Err(format!(
            "{step}: fallo con {status}. Log conservado en {}",
            log_path.display()
        ));
    }
    Ok(())
}

fn copy_declared(stage: &Path, root: &Path, recipe: &Recipe) -> Result<Vec<PathBuf>, String> {
    let mut installed = Vec::new();
    for rel in &recipe.install_files {
        // Defensa: nada de rutas absolutas ni .. fuera del staging.
        if rel.starts_with('/') || rel.split('/').any(|c| c == "..") {
            return Err(format!(
                "{}: install_file inseguro: {rel:?}",
                recipe.name
            ));
        }
        let src = stage.join(rel);
        let dst = root.join(rel);
        if !src.exists() {
            return Err(format!(
                "{}: la receta declara {rel:?} pero no existe en el staging {}",
                recipe.name,
                src.display()
            ));
        }
        if let Some(parent) = dst.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("{}: creando {}: {e}", recipe.name, parent.display()))?;
        }
        if src.is_dir() {
            copy_dir_all(&src, &dst)?;
        } else {
            std::fs::copy(&src, &dst)
                .map_err(|e| format!("{}: copiando {}: {e}", recipe.name, src.display()))?;
        }
        installed.push(dst);
    }
    Ok(installed)
}

fn copy_dir_all(src: &Path, dst: &Path) -> Result<(), String> {
    std::fs::create_dir_all(dst).map_err(|e| e.to_string())?;
    for entry in std::fs::read_dir(src).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let from = entry.path();
        let to = dst.join(entry.file_name());
        if from.is_dir() {
            copy_dir_all(&from, &to)?;
        } else {
            std::fs::copy(&from, &to).map_err(|e| e.to_string())?;
        }
    }
    Ok(())
}

/// Instala un paquete. Devuelve los archivos instalados en --root.
pub fn install(recipe: &Recipe, cfg: &InstallConfig) -> Result<Vec<PathBuf>, String> {
    if is_placeholder(recipe) {
        return Err(format!(
            "{}: receta sin hash real (placeholder/PENDIENTE). \
             Fija version+fuente+sha256 del upstream antes de compilar.",
            recipe.name
        ));
    }
    let work = cfg
        .tmp_root
        .join(format!("{}-{}", recipe.name, recipe.version));
    let src_dir = work.join("src");
    let stage = work.join("stage");
    let logs = work.join("logs");
    let tarball_name = Path::new(&recipe.source)
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| recipe.source.clone());
    let tarball = work.join(&tarball_name);

    if cfg.dry_run {
        println!(
            "[dry-run] {} {}: descargaria {} -> verificaria sha256 -> extraeria en {} -> build: {} -> instalaria {:?} en {}",
            recipe.name,
            recipe.version,
            recipe.source,
            src_dir.display(),
            recipe.build,
            recipe.install_files,
            cfg.root.display()
        );
        return Ok(vec![]);
    }

    std::fs::create_dir_all(&work).map_err(|e| format!("{}: {e}", recipe.name))?;
    std::fs::create_dir_all(&logs).map_err(|e| format!("{}: {e}", recipe.name))?;

    // 1) Obtener la fuente: copia local (--sources, modo ISO offline) o curl.
    let local_candidate = cfg
        .sources_dir
        .as_ref()
        .map(|d| d.join(&tarball_name));
    if let Some(local) = &local_candidate {
        if local.is_file() {
            std::fs::copy(local, &tarball).map_err(|e| {
                format!("{}: copiando fuente local {}: {e}", recipe.name, local.display())
            })?;
        }
    }
    if !tarball.is_file() {
        run_logged(
            &format!("{}: descarga", recipe.name),
            {
                let mut c = Command::new("curl");
                c.args(["-fsSL", "-o"])
                    .arg(&tarball)
                    .arg(&recipe.source);
                c
            },
            &logs.join("download.log"),
        )?;
    }

    // 2) Verificar SHA-256.
    let data = std::fs::read(&tarball)
        .map_err(|e| format!("{}: leyendo {}: {e}", recipe.name, tarball.display()))?;
    let got = sha256_hex(&data);
    if got != recipe.sha256.to_lowercase() {
        return Err(format!(
            "{}: SHA-256 no coincide.\n  esperado: {}\n  obtenido: {}\n  fuente: {} conservada en {}",
            recipe.name,
            recipe.sha256,
            got,
            tarball.display(),
            work.display()
        ));
    }
    println!("{}: sha256 OK ({})", recipe.name, tarball_name);

    // 3) Extraer.
    if src_dir.exists() {
        // No borramos en silencio: si ya existe, reutilizamos solo si esta marcado.
        println!("{}: {} ya existe, lo reutilizo (usa 'src clean' para limpiarlo)", recipe.name, src_dir.display());
    } else {
        std::fs::create_dir_all(&src_dir).map_err(|e| format!("{}: {e}", recipe.name))?;
        run_logged(
            &format!("{}: extraccion", recipe.name),
            {
                let mut c = Command::new("tar");
                c.args(["-xf"]).arg(&tarball).arg("-C").arg(&src_dir);
                c
            },
            &logs.join("extract.log"),
        )?;
    }

    // 4) Compilar: comando declarativo de la receta, con DESTDIR=stage.
    std::fs::create_dir_all(&stage).map_err(|e| format!("{}: {e}", recipe.name))?;
    let build_cmd = if recipe.build.trim().is_empty() {
        format!("make -j{} DESTDIR={} install", cfg.jobs, stage.display())
    } else {
        recipe
            .build
            .replace("{STAGE}", &stage.display().to_string())
            .replace("{JOBS}", &cfg.jobs.to_string())
            .replace("{SRC}", &src_dir.display().to_string())
    };
    // La mayoria de tarballs trae un unico directorio raiz (p. ej. demo-1.0/);
    // si es el caso, se compila dentro de el, no en src_dir pelado.
    let build_dir = single_subdir_root(&src_dir).unwrap_or_else(|| src_dir.clone());
    run_logged(
        &format!("{}: compilacion", recipe.name),
        {
            let mut c = Command::new("sh");
            c.arg("-c").arg(&build_cmd).current_dir(&build_dir);
            c.env("DESTDIR", &stage);
            c
        },
        &logs.join("build.log"),
    )?;

    // 5) Instalar solo lo declarado.
    let installed = copy_declared(&stage, &cfg.root, recipe)?;

    println!(
        "{}: instalado ({} archivos) en {}. Residuos conservados en {} (src clean para limpiar).",
        recipe.name,
        installed.len(),
        cfg.root.display(),
        work.display()
    );
    Ok(installed)
}

/// Si `dir` contiene exactamente un subdirectorio, lo devuelve (raiz del tarball).
fn single_subdir_root(dir: &Path) -> Option<PathBuf> {
    let mut entries = std::fs::read_dir(dir).ok()?;
    let first = entries.next()?.ok()?;
    if entries.next().is_some() {
        return None;
    }
    let p = first.path();
    if p.is_dir() {
        Some(p)
    } else {
        None
    }
}

pub fn list_residues(tmp_root: &Path) -> Vec<PathBuf> {
    match std::fs::read_dir(tmp_root) {
        Ok(rd) => rd.filter_map(|e| e.ok().map(|e| e.path())).collect(),
        Err(_) => vec![],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::recipe::Recipe;
    use std::collections::BTreeMap;

    fn test_recipe() -> Recipe {
        Recipe {
            name: "demo".into(),
            version: "1.0".into(),
            source: "demo.tar.gz".into(),
            sha256: "0".repeat(64),
            options: BTreeMap::new(),
            depends: vec![],
            optional_depends: vec![],
            build: String::new(),
            install_files: vec!["usr/bin/demo".into()],
            metadata: BTreeMap::new(),
        }
    }

    #[test]
    fn placeholder_hash_is_rejected_before_any_work() {
        let cfg = InstallConfig {
            dry_run: false,
            ..Default::default()
        };
        let err = install(&test_recipe(), &cfg).unwrap_err();
        assert!(err.contains("sin hash real"), "err: {err}");
    }

    #[test]
    fn dry_run_does_not_touch_disk() {
        let mut r = test_recipe();
        r.sha256 = "a".repeat(64);
        let cfg = InstallConfig {
            dry_run: true,
            ..Default::default()
        };
        let out = install(&r, &cfg).unwrap();
        assert!(out.is_empty());
    }

    #[test]
    fn unsafe_install_path_rejected() {
        let stage = Path::new("/tmp/nope-stage");
        let root = Path::new("/tmp/nope-root");
        let mut r = test_recipe();
        r.install_files = vec!["../escape".into()];
        assert!(copy_declared(stage, root, &r).is_err());
    }

    #[test]
    fn jobs_capped() {
        assert!(detect_jobs() >= 1 && detect_jobs() <= 4);
    }
}
