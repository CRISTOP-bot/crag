# Seed GNU mínima + rustc — manifiesto

Único escalón preconstruido. Se verifica por SHA-256 fijado aquí antes de usar.
**Ningún hash está fijado todavía**: hasta fijar versión+hash reales de cada
pieza, el script `00-verify-seed.sh` debe fallar. No rellenar con hashes de ejemplo.

| Pieza | Versión | SHA-256 | Procedencia |
|---|---|---|---|
| gcc (bootstrap) | PENDIENTE | PENDIENTE | upstream oficial |
| binutils (bootstrap) | PENDIENTE | PENDIENTE | upstream oficial |
| make (bootstrap) | PENDIENTE | PENDIENTE | upstream oficial |
| rustc (bootstrap) | PENDIENTE | PENDIENTE | upstream oficial (rust-lang.org) |
| busybox o equivalente | PENDIENTE | PENDIENTE | upstream oficial |

Regla: nunca "última versión" sin fijar. Cada release de ISO fija versión+hash.
