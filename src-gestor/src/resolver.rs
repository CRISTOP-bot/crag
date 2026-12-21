//! Resolvedor de dependencias de `src` v0.
//!
//! Orden correct: post-orden DFS (dependencias antes que el paquete).
//! Detecta ciclos y dependencias faltantes. Las opcionales solo entran
//! si fueron seleccionadas explicitamente (interactivo o --with-optional).

use std::collections::{BTreeMap, HashSet};

use crate::recipe::Recipe;

#[derive(Debug, Clone, PartialEq)]
pub struct Plan {
    /// Nombres en orden de compilacion (dependencias primero).
    pub order: Vec<String>,
}

/// Indexa recetas por nombre. Falla si hay duplicados.
pub fn index(recipes: Vec<Recipe>) -> Result<BTreeMap<String, Recipe>, String> {
    let mut map = BTreeMap::new();
    for r in recipes {
        let name = r.name.clone();
        if map.insert(name.clone(), r).is_some() {
            return Err(format!("receta duplicada en el indice: {name}"));
        }
    }
    Ok(map)
}

/// Resuelve `targets` contra el indice.
/// `include_optional`: nombres de paquetes opcionales a incluir (explícitos).
pub fn resolve(
    index: &BTreeMap<String, Recipe>,
    targets: &[String],
    include_optional: &HashSet<String>,
) -> Result<Plan, String> {
    let mut order: Vec<String> = Vec::new();
    let mut done: HashSet<String> = HashSet::new();
    let mut visiting: Vec<String> = Vec::new();

    fn visit(
        name: &str,
        index: &BTreeMap<String, Recipe>,
        include_optional: &HashSet<String>,
        order: &mut Vec<String>,
        done: &mut HashSet<String>,
        visiting: &mut Vec<String>,
    ) -> Result<(), String> {
        if done.contains(name) {
            return Ok(());
        }
        if visiting.iter().any(|n| n == name) {
            let mut cycle = visiting.clone();
            cycle.push(name.to_string());
            return Err(format!("ciclo de dependencias: {}", cycle.join(" -> ")));
        }
        let recipe = index
            .get(name)
            .ok_or_else(|| format!("receta no encontrada: {name}"))?
            .clone();
        visiting.push(name.to_string());
        for dep in &recipe.depends {
            visit(dep, index, include_optional, order, done, visiting)?;
        }
        for dep in &recipe.optional_depends {
            if include_optional.contains(dep) {
                visit(dep, index, include_optional, order, done, visiting)?;
            }
        }
        visiting.pop();
        done.insert(name.to_string());
        order.push(name.to_string());
        Ok(())
    }

    for t in targets {
        visit(t, index, include_optional, &mut order, &mut done, &mut visiting)?;
    }
    Ok(Plan { order })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::recipe::Recipe;

    fn test_recipe(name: &str, depends: &[&str]) -> Recipe {
        Recipe {
            name: name.into(),
            version: "0".into(),
            source: format!("{name}.tar.gz"),
            sha256: "0".repeat(64),
            options: Default::default(),
            depends: depends.iter().map(|s| s.to_string()).collect(),
            optional_depends: vec![],
            build: String::new(),
            install_files: vec!["usr/bin/x".into()],
            metadata: Default::default(),
        }
    }

    #[test]
    fn topological_order_deps_first() {
        let idx = index(vec![
            test_recipe("a", &["b", "c"]),
            test_recipe("b", &["c"]),
            test_recipe("c", &[]),
        ])
        .unwrap();
        let plan = resolve(&idx, &["a".into()], &HashSet::new()).unwrap();
        assert_eq!(plan.order, vec!["c", "b", "a"]);
    }

    #[test]
    fn cycle_detected() {
        let idx = index(vec![test_recipe("a", &["b"]), test_recipe("b", &["a"])]).unwrap();
        assert!(resolve(&idx, &["a".into()], &HashSet::new()).is_err());
    }

    #[test]
    fn optional_only_when_requested() {
        let b = test_recipe("b", &[]);
        let mut a = test_recipe("a", &[]);
        a.optional_depends = vec!["b".into()];
        let idx = index(vec![a, b]).unwrap();
        let without = resolve(&idx, &["a".into()], &HashSet::new()).unwrap();
        assert_eq!(without.order, vec!["a"]);
        let mut sel = HashSet::new();
        sel.insert("b".to_string());
        let with = resolve(&idx, &["a".into()], &sel).unwrap();
        assert_eq!(with.order, vec!["b", "a"]);
    }
}
