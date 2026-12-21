//! `src` v0 — gestor source-first de crag (port para Linux, en desarrollo).
//!
//! Subcomandos v0:
//!   src resolve [--repo DIR]... [--with-optional NAME]... <pkg>...
//!       Resuelve dependencias y muestra el plan en orden de compilacion.
//!   src clean [--tmp DIR]
//!       Lista residuos en el area temporal y, con confirmacion, los borra.
//!       Por diseno NADA se borra silenciosamente: sin --yes solo lista.
//!
//! La descarga/compilacion/instalacion real es la siguiente fase (ver docs/src-plan.md).

mod recipe;
mod resolver;

use std::collections::HashSet;
use std::io::{IsTerminal, Write};
use std::path::{Path, PathBuf};

fn usage() -> ! {
    eprintln!(
        "uso:\n\
         \x20 src resolve [--repo DIR]... [--with-optional NAME]... <pkg>...\n\
         \x20 src clean [--tmp DIR] [--yes]\n\
         \x20 src --help\n\
         \n\
         Las recetas se buscan como <repo>/<nombre>.recipe\n\
         o, si --repo se omite, en $SRC_REPO o ./distro/recipes/base"
    );
    std::process::exit(2);
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(|s| s.as_str()) {
        Some("--help") | Some("-h") | None => usage(),
        Some("resolve") => cmd_resolve(&args[1..]),
        Some("clean") => cmd_clean(&args[1..]),
        Some(other) => {
            eprintln!("src: subcomando desconocido: {other}");
            usage();
        }
    }
}

fn cmd_resolve(args: &[String]) {
    let mut repos: Vec<PathBuf> = Vec::new();
    let mut with_optional: HashSet<String> = HashSet::new();
    let mut targets: Vec<String> = Vec::new();

    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--repo" => {
                i += 1;
                let Some(dir) = args.get(i) else { usage() };
                repos.push(PathBuf::from(dir));
            }
            "--with-optional" => {
                i += 1;
                let Some(name) = args.get(i) else { usage() };
                with_optional.insert(name.clone());
            }
            other if !other.starts_with('-') => targets.push(other.to_string()),
            other => {
                eprintln!("src resolve: opcion desconocida: {other}");
                usage();
            }
        }
        i += 1;
    }
    if targets.is_empty() {
        eprintln!("src resolve: falta al menos un paquete");
        usage();
    }
    if repos.is_empty() {
        let dir = std::env::var("SRC_REPO")
            .unwrap_or_else(|_| "distro/recipes/base".to_string());
        repos.push(PathBuf::from(dir));
    }

    // Cargar todas las recetas de los repos (dir de .recipe) + targets directos.
    let mut recipes = Vec::new();
    let mut seen: HashSet<PathBuf> = HashSet::new();
    let mut queue: Vec<PathBuf> = targets.iter().map(|t| t.clone()).collect();
    // targets pueden ser nombres; se resuelven buscando en los repos.
    let mut loaded: HashSet<String> = HashSet::new();
    let mut pending: Vec<String> = queue.drain(..).collect();

    while let Some(name) = pending.pop() {
        if loaded.contains(&name) {
            continue;
        }
        let mut found: Option<PathBuf> = None;
        for repo in &repos {
            let candidate = repo.join(format!("{name}.recipe"));
            if candidate.is_file() {
                found = Some(candidate);
                break;
            }
        }
        let Some(path) = found else {
            eprintln!("src resolve: no encontre receta para {name:?} en {:?}", repos);
            std::process::exit(1);
        };
        seen.insert(path.clone());
        match recipe::Recipe::load(&path) {
            Ok(r) => {
                for d in r.depends.iter().chain(r.optional_depends.iter()) {
                    if with_optional.contains(d) || r.depends.contains(d) {
                        pending.push(d.clone());
                    }
                }
                loaded.insert(name);
                recipes.push(r);
            }
            Err(e) => {
                eprintln!("src resolve: {e}");
                std::process::exit(1);
            }
        }
    }
    let _ = seen;

    let index = match resolver::index(recipes) {
        Ok(idx) => idx,
        Err(e) => {
            eprintln!("src resolve: {e}");
            std::process::exit(1);
        }
    };

    // Pregunta interactiva por opcionales no seleccionadas.
    if std::io::stdin().is_terminal() {
        let mut asked: HashSet<String> = HashSet::new();
        for r in index.values() {
            for opt in &r.optional_depends {
                if !with_optional.contains(opt) && asked.insert(opt.clone()) {
                    print!("Instalar dependencia opcional {opt:?} de {}? [s/N]: ", r.name);
                    let _ = std::io::stdout().flush();
                    let mut line = String::new();
                    let _ = std::io::stdin().read_line(&mut line);
                    let ans = line.trim().to_lowercase();
                    if ans == "s" || ans == "si" || ans == "sí" || ans == "y" || ans == "yes" {
                        with_optional.insert(opt.clone());
                    }
                }
            }
        }
    }

    match resolver::resolve(&index, &targets, &with_optional) {
        Ok(plan) => {
            println!("Plan de compilacion ({} paquetes):", plan.order.len());
            for (n, name) in plan.order.iter().enumerate() {
                let r = &index[name];
                println!(
                    "  {:>2}. {:<16} {}  ({} archivos instalables)",
                    n + 1,
                    r.name,
                    r.version,
                    r.install_files.len()
                );
            }
        }
        Err(e) => {
            eprintln!("src resolve: {e}");
            std::process::exit(1);
        }
    }
}

fn cmd_clean(args: &[String]) {
    let mut tmp = PathBuf::from("/tmp/src-builds");
    let mut yes = false;
    let mut i = 0;
    while i < args.len() {
        match args[i].as_str() {
            "--tmp" => {
                i += 1;
                let Some(dir) = args.get(i) else { usage() };
                tmp = PathBuf::from(dir);
            }
            "--yes" => yes = true,
            other => {
                eprintln!("src clean: opcion desconocida: {other}");
                usage();
            }
        }
        i += 1;
    }

    println!("Residuos en {}:", tmp.display());
    let entries: Vec<PathBuf> = match std::fs::read_dir(&tmp) {
        Ok(rd) => rd.filter_map(|e| e.ok().map(|e| e.path())).collect(),
        Err(_) => {
            println!("  (nada; el directorio no existe o esta vacio)");
            return;
        }
    };
    if entries.is_empty() {
        println!("  (vacio)");
        return;
    }
    for p in &entries {
        let meta = std::fs::symlink_metadata(p).ok();
        let kind = meta
            .as_ref()
            .map(|m| if m.is_dir() { "dir" } else { "file" })
            .unwrap_or("?");
        println!("  [{kind}] {}", p.display());
    }
    println!(
        "Aviso: estos temporales pueden perderse al reiniciar. \
         Revísalos antes de borrarlos."
    );
    if !yes {
        println!("Nada borrado. Para borrar de verdad: src clean --tmp {} --yes", tmp.display());
        return;
    }
    if !std::io::stdin().is_terminal() {
        eprintln!("src clean: --yes sin terminal interactiva; me niego a borrar sin confirmacion.");
        std::process::exit(1);
    }
    print!("Borrar {} elemento(s) de {}? [s/N]: ", entries.len(), tmp.display());
    let _ = std::io::stdout().flush();
    let mut line = String::new();
    let _ = std::io::stdin().read_line(&mut line);
    let ans = line.trim().to_lowercase();
    if ans != "s" && ans != "si" && ans != "sí" {
        println!("Cancelado; nada borrado.");
        return;
    }
    let mut ok = true;
    for p in &entries {
        let res = if p.is_dir() {
            std::fs::remove_dir_all(p)
        } else {
            std::fs::remove_file(p)
        };
        if let Err(e) = res {
            eprintln!("src clean: no pude borrar {}: {e}", p.display());
            ok = false;
        }
    }
    if ok {
        println!("Limpieza terminada.");
    }
    std::process::exit(if ok { 0 } else { 1 });
}
