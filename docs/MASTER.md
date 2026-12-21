# Documento maestro — crag

Reúne las decisiones tomadas. Distingue siempre **confirmado**, **propuesta** y **pendiente**.
No se han inventado decisiones no especificadas.

## Identidad y filosofía — confirmado

- Distribución Linux independiente, source-first, minimalista, para usuarios avanzados.
- Nombre actual: `crag` (todavía puede cambiar). Gestor de paquetes: `src`.
- Se construye desde código fuente; los paquetes binarios preconstruidos no son la vía normal.
- El usuario debe poder modificar prácticamente cualquier aspecto, sin tener que programar
  para instalar o mantener paquetes. Sí se espera que edite configuraciones, recetas y
  opciones de compilación.
- La dificultad está en comprender y controlar el sistema, no en tareas administrativas absurdas.
- Sin bloatware ni componentes innecesarios. Base pequeña, transparente y técnicamente coherente.
- No imponer decisiones cuando puedan ofrecerse opciones configurables.

## Plataforma — confirmado

- x86_64 exclusivamente. Kernel Linux vanilla, sin parches de terceros.
- libc: musl. Init: OpenRC. Shell predeterminada: `nsh`.
- Compilador predeterminado: GCC. Bootloader: GRUB por defecto, pero cambiable.
- Rolling release. Filesystem: elección del usuario entre opciones compatibles, sin default fijado.

## ISO única — confirmado / actualizado 2026-12-21

Una sola ISO oficial, instalable sin Internet, con: kernel y entorno Live, GRUB,
OpenRC, `nsh`, GCC/Binutils/Make y herramientas de compilación, Rust, Coreutils,
Util-linux, Findutils, Procps, herramientas de particionado/filesystems, herramientas
de red, Git/curl y certificados, GDB/strace y depuración, `src`, recetas oficiales,
fuentes del sistema base, documentación local en PDF y texto, herramientas de rescate,
y Xorg + Openbox + MuPDF para la documentación gráfica.

La terminal es el entorno principal; el escritorio no arranca automáticamente.
`nsh` es la shell del Live y del sistema instalado.

## Instalación — confirmado

Manual desde `nsh`, con comandos normales de Linux (`lsblk`, `fdisk`/`parted`,
`mkfs.*`, `mount`, `chroot`, `ip`, `ping`, `nano`/`vi`, `make`, `gcc`,
`src install @base`, `grub-install`). Sin instalador gráfico ni asistente que
oculte las operaciones. El usuario controla particiones, montaje, compilación,
configuración y arranque.

## Gestor `src` — confirmado

Rust, desarrollado inicialmente como port para Linux antes de que exista crag.
Resuelve dependencias automáticamente, compila en orden correcto, pregunta antes
de dependencias opcionales, permite personalizar opciones/features/dependencias/
parches/parámetros por paquete, global o individual (individual sobrescribe),
soporta repos oficiales/personales/terceros con prioridades elegibles, recetas
oficiales con controles estrictos de calidad, e infraestructura gratuita y libre.

Flujo: solicitud → resolución → pregunta de opcionales → descarga de fuentes →
árbol temporal en `/tmp` → configurar/compilar en orden → reunir archivos
instalables declarados por la receta → instalar → informar residuos en `/tmp`.
Los residuos no se borran silenciosamente; se avisa qué quedó y que puede
perderse al reiniciar; existe `src clean`. Fallos conservan logs. Paralelismo
permitido, con detección de recursos y límites manuales de CPU/memoria/concurrencia.

Las recetas son declarativas, propias, editables sin programar, y deben expresar
como mínimo: fuentes, versiones, hashes, dependencias, dependencias opcionales,
opciones de configuración, pasos de compilación, archivos instalables y metadatos.
**El formato y la sintaxis exactos están pendientes.**

## Bootstrap — decisión 2026-12-21

Todo se compila desde 0, como Gentoo, con una **seed GNU mínima + rustc** como
único escalón preconstruido, verificado y documentado. La seed no es un repo
binario tradicional ni la vía normal de instalación: sirve para arrancar la
cadena, y la toolchain completa debe reconstruirse desde las fuentes de la ISO.
Ver `docs/bootstrap.md`.

## Actualizaciones — confirmado / pendiente

Rolling release, comportamiento de actualización configurable, el usuario elige
qué paquetes actualizar y cuándo, y debe poder reconstruir paquetes con recetas
modificadas. **Pendiente:** diseño final de rollback, bloqueo de versiones y gestión de ABI.

## Pendientes — no inventar respuestas

Preguntar de una en una si se retoma el diseño:

- Nombre definitivo de la distribución.
- Seed GNU mínima + rustc: versiones exactas, procedencia y verificación por pieza.
- Formato y sintaxis exacta de las recetas declarativas.
- Diseño interno del resolvedor de dependencias.
- Aislamiento/sandbox de compilaciones.
- Instalaciones transaccionales y recuperación ante fallos.
- Formato de paquetes instalados y base de datos local.
- Política de ABI y reconstrucción de dependencias.
- Sistema de firmas y claves.
- Detalles del bootstrap inicial y toolchain.
- Componentes exactos del sistema base.
- Escritorio y visor PDF del entorno Live.
- Instalador.
- Sistemas de archivos soportados oficialmente.
- Estrategia de pruebas, releases y documentación.
- Licencias y gobernanza del proyecto.

## Instrucciones para continuar

Actuar como arquitecto y colaborador técnico. Distinguir confirmado/propuesta/pendiente.
No inventar estructura de repo, archivos, código ni estado de implementación.
Inspeccionar antes de modificar un proyecto real. Verificar documentación vigente
cuando sea necesario. Proponer soluciones implementables. No agregar componentes,
servicios ni dependencias sin justificar necesidad. Preguntar de una en una con
ejemplo práctico. No volver a preguntar si algo debe ser modificable: ya está decidido.
No afirmar nada implementado sin evidencia en código y pruebas. Mantener el objetivo:
una distribución source-first real, no scripts que invoquen un gestor ajeno.
