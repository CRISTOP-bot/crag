# Bootstrap de crag — arquitectura

Estado: **diseño confirmado en filosofía, pendiente en piezas exactas.**
Todavía no existe ISO, seed ensamblada ni toolchain reconstruida. Nada de esto
debe leerse como implementado.

## Principio

Tres cosas distintas, que no deben confundirse:

1. **Seed de arranque:** binarios precompilados mínimos para poder ejecutar algo
   en una máquina vacía. Es un andamio, no un repositorio de paquetes.
2. **Fuentes en la ISO:** todo el código fuente del sistema base y de la toolchain,
   para instalar y reconstruir sin Internet.
3. **Toolchain reconstruida:** GCC, Binutils, musl y Rust compilados dentro de crag
   desde esas fuentes. Esto es lo que convierte el bootstrap en real.

Todo se compila desde 0, como Gentoo, **con una seed GNU mínima + rustc** como
único escalón preconstruido. Esa seed se audita por pieza, se verifica por
hash/firma y se declara explícitamente como confianza heredada hasta que la
Etapa 5 la jubile.

## Por qué hace falta seed

La cadena es circular sin un primer escalón ejecutable:

- GCC necesita Binutils y Make ya compilados.
- musl necesita un GCC que ya funcione.
- `src` necesita Rust, y Rust necesita Rust para compilarse.

Un bootstrap peldaño a peldaño estilo stage0 hasta llegar a Rust no tiene
camino práctico hoy: serían años de trabajo antes de tocar `src`. Por eso se
acepta una seed GNU mínima preconstruida y se reconstruye todo lo demás desde
fuentes verificadas dentro de la propia ISO. La siguiente versión ya no la
necesitará para `src`, porque `src` compilará Rust desde fuentes.

## Contenido propuesto de la seed

Mínimo y cerrado. Si una pieza no es imprescindible para arrancar, no entra.

| Pieza | Uso exclusivo |
|---|---|
| Kernel vanilla + GRUB + initramfs mínimo | Arrancar la máquina y llegar a `nsh` |
| GCC preconstruido mínimo (seed) | Compilar Binutils/musl en la primera pasada |
| Binutils preconstruido mínimo (seed) | Enlazar y armar la primera toolchain |
| Make preconstruido (seed) | Orquestar la cadena sin scripts gigantes |
| `rustc` preconstruido (seed) | Compilar el primer `src`; única pieza grande |
| BusyBox o equivalente crítico | `mount`, `chroot`, `lsblk`, red inicial, rescate |

Fuera de la seed, compilados desde fuentes de la ISO: Binutils, GCC, musl,
Rust, coreutils, util-linux, findutils, procps, OpenRC, `nsh`, herramientas de
particionado/filesystems, red, Git/curl, GDB/strace, Xorg/Openbox/MuPDF y todo `@base`.

**Pendiente:** versiones exactas de cada pieza de la seed, procedencia
(upstream oficial vs. compilación propia documentada) y mecanismo de
verificación por pieza (hash fijado en receta + firma upstream cuando exista).

## Cadena de construcción

### Etapa 0 — Arranque
Kernel vanilla + GRUB + initramfs mínimo. Solo lo necesario para montar la raíz
Live y llegar a `nsh`.

### Etapa 1 — Seed
Se verifica hash/firma de cada pieza contra la receta. Sin seed verificada no se
continúa: en modo offline no hay segunda oportunidad.

### Etapa 2 — Toolchain base de crag
Con la seed se compilan desde las fuentes de la ISO, en este orden:
Binutils → GCC (paso 1) → kernel headers → **musl** → GCC (paso 2, contra musl).
GCC se compila dos veces para no arrastrar la libc de la seed (glibc) al sistema final.
Recién ahí existe una toolchain nativa de crag.

### Etapa 3 — `src` en Rust
Se compila con el `rustc` de la seed, enlazado contra musl y la toolchain de la
Etapa 2. Desde aquí, `src` gestiona recetas.

### Etapa 4 — Sistema base
`src install @base` compila todo lo demás desde fuentes offline, verificando
hash y, cuando corresponda, firma de cada fuente.

### Etapa 5 — Reproducibilidad (criterio de aceptación)
Recompilar la toolchain de la Etapa 2 usando la toolchain reconstruida —no la
seed— y comparar hashes. Si coinciden, el bootstrap está cerrado y la seed queda
formalmente jubilada para esa versión. Si no coinciden, la seed sigue siendo
confianza heredada y hay que decirlo en la release.

## Fuentes necesarias en la ISO

Por cada componente del bootstrap y de `@base`: tarball + hash SHA-256 (+ firma
upstream cuando exista) + receta `src` correspondiente + posición en el orden
topológico que `src` ya resolvió. Sin las fuentes, la ISO offline sería solo
otro repositorio binario disfrazado, que es justo lo que `src` debe evitar.

## Riesgos técnicos

- **Rust es el eslabón débil.** La seed incluye un `rustc` preconstruido opaco
  a efectos de auditoría línea a línea; se mitiga verificándolo por
  hash/firma upstream y jubilándolo en cuanto `src` pueda compilar Rust desde
  fuentes, pero no desaparece por decreto.
- **musl obliga a doble GCC.** Compilar GCC una sola vez arrastraría glibc.
- **Un hash/firma roto bloquea offline.** Una sola fuente crítica corrupta
  deja la ISO ininstalable sin red. La ISO debe verificarse entera antes de release.
- **Tiempo de compilación.** Reconstruir GCC y Rust desde el principio mínimo
  será lento en hardware modesto. `src` debe permitir limitar CPU, memoria y
  concurrencia para no saturar equipos pequeños. Es el precio honesto del modelo.

## Decisiones pendientes del bootstrap

- Versiones y procedencia exactas de cada pieza de la seed GNU mínima + rustc.
- Si la seed se compila una vez en el proyecto y se publica con hash fijado,
  o se descarga de upstream con hash fijado — nunca “última versión” sin fijar.
- Política de actualización de la seed entre releases de la ISO.
- Mecanismo exacto de comparación de hashes de la Etapa 5.
- Sandbox/aislamiento de las compilaciones del bootstrap.
