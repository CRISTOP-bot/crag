# crag

Distribución Linux **source-first**, minimalista y rolling release para usuarios avanzados.
Todo se compila desde código fuente, como Gentoo — pero sin atajos ocultos.

> **Estado:** diseño fundacional. Este repositorio **todavía no contiene una ISO instalable**
> ni un `src` funcional. Contiene las decisiones confirmadas, la arquitectura del bootstrap
> y el plan de construcción. Nada aquí debe leerse como “ya implementado” hasta que exista
> código y prueba que lo respalde.

## Filosofía

- Compilación desde fuentes como vía normal de instalación. Sin paquetes binarios preconstruidos.
- Control real del usuario sobre prácticamente todo: particiones, montaje, compilación, configuración y arranque.
- Sin bloatware, sin automatismos ocultos, transparencia en cada operación.
- La dificultad debe estar en comprender y controlar el sistema, no en errores artificiales.
- No sacrificar estabilidad ni seguridad para parecer “más hardcore”.

## Base confirmada

| Componente | Decisión |
|---|---|
| Arquitectura | x86_64 exclusivamente |
| Kernel | Linux vanilla, sin parches de terceros |
| libc | musl |
| Init | OpenRC |
| Shell | `nsh` — tanto en Live como en el sistema instalado |
| Compilador | GCC (predeterminado) |
| Bootloader | GRUB por defecto, reemplazable |
| Modelo | Rolling release |
| Gestor de paquetes | `src`, en Rust, desarrollado primero como port para Linux |
| ISO | Una sola ISO oficial, instalable offline |

La terminal es el entorno principal. El escritorio **no** arranca automáticamente:
Xorg + Openbox + MuPDF existen solo como apoyo para consultar la documentación en PDF.

## Instalación

Manual, desde `nsh`, con comandos normales de Linux. Sin instalador gráfico
ni asistente que esconda las operaciones:

```sh
lsblk
fdisk          # o parted
mkfs.ext4      # el filesystem lo elige el usuario
mount
chroot
ip
ping
make
gcc
src install @base
grub-install
```

## Gestor `src`

- Rust. Compilación desde fuentes. Resolución automática de dependencias.
- Pregunta antes de instalar dependencias opcionales. Compila en orden correcto.
- Opciones globales y por paquete (la individual sobrescribe a la global).
- Recetas declarativas propias, editables sin programar.
- Repositorios oficiales, personales y de terceros, con prioridades configurables.
- Verificación de fuentes, hashes y firmas. Compilación paralela configurable.
- Fuentes y trabajos temporales bajo `/tmp`.
- **Nada se borra silenciosamente:** al terminar avisa qué quedó en `/tmp`,
  advierte que puede perderse al reiniciar y ofrece `src clean` manual.
- Si una compilación falla, conserva logs útiles para depuración.

## Bootstrap — decisión vigente

**Todo se compila desde 0, como Gentoo, con una seed GNU mínima + rustc.**

La ISO debe poder reconstruir su toolchain desde fuentes sin Internet, pero
una máquina vacía no tiene compilador. Por eso la seed es el escalón fundacional
y único preconstruido: GCC, Binutils y Make mínimos + un `rustc` preconstruido,
verificados por hash/firma y documentados como confianza heredada. Con esa seed
se compilan Binutils → GCC → headers → musl → GCC contra musl → `src` → `@base`,
y el criterio de aceptación es poder recompilar la toolchain con ella misma
y obtener hashes idénticos. Detalle completo en [docs/bootstrap.md](docs/bootstrap.md).

## Documentos

- [docs/MASTER.md](docs/MASTER.md) — documento maestro: confirmado vs. propuesta vs. pendiente.
- [docs/bootstrap.md](docs/bootstrap.md) — arquitectura del bootstrap y cadena de herramientas.
- [docs/src-plan.md](docs/src-plan.md) — plan de `src`: recetas, resolvedor, `/tmp`, paralelismo.

## Qué sigue

1. Definir formato y sintaxis exacta de las recetas declarativas.
2. Diseñar el resolvedor interno de `src` y su port para Linux.
3. Fijar componentes exactos del sistema base (`@base`) y su orden topológico.
4. Definir instalador manual documentado, escritorio/visor del Live y estrategia de releases.

Licencia y gobernanza: pendientes por decisión explícita — ver `docs/MASTER.md`.
