//! Recetas declarativas v0 de `src`.
//!
//! Formato v0 (decidido al crear la distro, todavia afinable):
//! texto linea a linea `clave = valor`, comentarios con `#`.
//! Listas separadas por comas. Campos obligatorios: name, version, source, sha256.

use std::collections::BTreeMap;
use std::path::Path;

#[derive(Debug, Clone, PartialEq)]
pub struct Recipe {
    pub name: String,
    pub version: String,
    pub source: String,
    pub sha256: String,
    /// Todas las opciones (configure, features, parches...) como texto por clave.
    pub options: BTreeMap<String, String>,
    /// Dependencias obligatorias (nombres de receta).
    pub depends: Vec<String>,
    /// Dependencias opcionales: `src` debe preguntar antes de incluirlas.
    pub optional_depends: Vec<String>,
    /// Comando de compilacion declarativo (shell). Placeholders: {STAGE} {JOBS} {SRC}.
    /// Si falta/vacio, `src` usa `make -j{JOBS} DESTDIR={STAGE} install`.
    pub build: String,
    /// Archivos/rutas que la receta declara como instalables (relativos al staging).
    pub install_files: Vec<String>,
    /// Metadatos libres (maintainer, license, homepage...).
    pub metadata: BTreeMap<String, String>,
}

impl Recipe {
    pub fn parse(text: &str, origin: &str) -> Result<Recipe, String> {
        let mut name = String::new();
        let mut version = String::new();
        let mut source = String::new();
        let mut sha256 = String::new();
        let mut options = BTreeMap::new();
        let mut depends = Vec::new();
        let mut opt_depends = Vec::new();
        let mut build = String::new();
        let mut install_files = Vec::new();
        let mut metadata = BTreeMap::new();

        for (i, raw) in text.lines().enumerate() {
            let line = raw.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let Some((key, value)) = line.split_once('=') else {
                return Err(format!("{origin}:{}: linea sin '=': {raw:?}", i + 1));
            };
            let key = key.trim();
            let value = value.trim();
            match key {
                "name" => name = value.to_string(),
                "version" => version = value.to_string(),
                "source" => source = value.to_string(),
                "sha256" => sha256 = value.to_string(),
                "depends" => depends = split_list(value),
                "optional_depends" => opt_depends = split_list(value),
                "build" => build = value.to_string(),
                "install_files" => install_files = split_list(value),
                _ if key.starts_with("option.") => {
                    options.insert(key.trim_start_matches("option.").to_string(), value.to_string());
                }
                _ if key.starts_with("meta.") => {
                    metadata.insert(key.trim_start_matches("meta.").to_string(), value.to_string());
                }
                other => {
                    return Err(format!("{origin}:{}: clave desconocida {other:?}", i + 1));
                }
            }
        }

        if name.is_empty() { return Err(format!("{origin}: falta 'name'")); }
        if version.is_empty() { return Err(format!("{origin}: falta 'version'")); }
        if source.is_empty() { return Err(format!("{origin}: falta 'source'")); }
        if sha256.is_empty() { return Err(format!("{origin}: falta 'sha256'")); }
        if sha256.len() != 64 || !sha256.chars().all(|c| c.is_ascii_hexdigit()) {
            return Err(format!("{origin}: 'sha256' debe ser SHA-256 hex de 64 caracteres"));
        }
        if install_files.is_empty() {
            return Err(format!("{origin}: 'install_files' vacio; la receta debe declarar que instala"));
        }

        Ok(Recipe {
            name,
            version,
            source,
            sha256: sha256.to_lowercase(),
            options,
            depends,
            optional_depends: opt_depends,
            build,
            install_files,
            metadata,
        })
    }

    pub fn load(path: &Path) -> Result<Recipe, String> {
        let text = std::fs::read_to_string(path)
            .map_err(|e| format!("{}: {e}", path.display()))?;
        Recipe::parse(&text, &path.display().to_string())
    }
}

fn split_list(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAMPLE: &str = "\
# receta de prueba
name = musl
version = 0.0-test
source = musl-test.tar.gz
sha256 = 0000000000000000000000000000000000000000000000000000000000000000
depends =
optional_depends = docs
option.prefix = /usr
option.enable-foo = yes
install_files = lib/libc.a, include/stdio.h
meta.maintainer = equipo crag
";

    #[test]
    fn parses_full_recipe() {
        let r = Recipe::parse(SAMPLE, "test").unwrap();
        assert_eq!(r.name, "musl");
        assert_eq!(r.optional_depends, vec!["docs"]);
        assert_eq!(r.options.get("prefix").unwrap(), "/usr");
        assert_eq!(r.install_files.len(), 2);
    }

    #[test]
    fn rejects_bad_hash() {
        assert!(Recipe::parse(&SAMPLE.replace("0000000000000000000000000000000000000000000000000000000000000000", "xyz"), "test").is_err());
    }

    #[test]
    fn rejects_unknown_key() {
        assert!(Recipe::parse(&format!("{SAMPLE}bogus = 1\n"), "test").is_err());
    }
}
