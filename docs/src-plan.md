# Plan de `src` — gestor de paquetes source-first

Estado: **plan de diseño. `src` todavía no existe como código en este repo.**
Este documento fija el comportamiento esperado; no afirma implementación.

## Rol

`src` es el corazón de crag: instala, actualiza y reconstruye paquetes compilando
siempre desde código fuente. Se desarrolla primero como port para Linux, antes de
que exista crag como sistema, para poder probarlo sobre hosts reales.

## Comportamiento confirmado

### Resolución y compilación
- Resuelve dependencias automáticamente y compila en el orden correcto.
- Antes de dependencias opcionales, pregunta al usuario cuáles instalar.
- Cada paquete puede contener binario, bibliotecas, módulos, recursos,
  documentación, datos y configuración: la receta declara qué archivos se instalan.
- No asumir que cada proyecto produce un único ejecutable.

### Configuración
- Opciones globales y por paquete; la configuración individual sobrescribe a la global.
- Personalizable por paquete: opciones de compilación, características (`features`),
  dependencias, parches y parámetros.
- Modificar una receta no debe exigir programar: editar parámetros y campos declarativos.
- Personalizaciones avanzadas permitidas cuando sean técnicamente viables.

### Flujo de instalación
1. El usuario solicita instalar un paquete.
2. `src` resuelve dependencias.
3. `src` presenta las dependencias opcionales y pregunta cuáles instalar.
4. `src` descarga el código fuente.
5. `src` prepara el árbol de trabajo temporal bajo `/tmp`.
6. `src` configura y compila el paquete y sus dependencias en orden correcto.
7. `src` reúne todos los archivos instalables declarados por la receta.
8. `src` instala el paquete en el sistema.
9. `src` informa qué artefactos o archivos sobraron en el área temporal.

### Residuos y limpieza
- Los residuos temporales **no** se borran silenciosamente al terminar.
- Al finalizar, `src` avisa claramente qué quedó en `/tmp` y advierte que los
  archivos temporales pueden perderse al reiniciar.
- El usuario debe poder revisarlos antes de reiniciar.
- Existe `src clean` para revisar y eliminar manualmente residuos de compilación.
- Una compilación fallida conserva registros útiles para depuración.

### Paralelismo y recursos
- Compilación paralela permitida.
- `src` detecta los recursos disponibles y ajusta la concurrencia para no
  saturar equipos modestos.
- El usuario puede configurar manualmente límites de CPU, memoria y concurrencia.

## Recetas declarativas

Formato propio y declarativo — no scripts gigantes de shell.

Como mínimo deben expresar: fuentes, versiones, hashes, dependencias,
dependencias opcionales, opciones de configuración, pasos de compilación,
archivos instalables y metadatos.

**Pendiente y bloqueante:** formato y sintaxis exacta. Hasta fijarlo no debe
escribirse código de `src` asumiendo una sintaxis.

### Ejemplo ilustrativo (no es el formato final)

Solo para mostrar la información que una receta debe poder expresar. La sintaxis
real se decidirá en el diseño de recetas y puede diferir por completo.

```text
# EJEMPLO ILUSTRATIVO — no es el formato decidido
package: musl
version: "<pendiente>"
source: "<pendiente de fijar junto a la versión>"
hash:   "<sha256 pendiente>"
depends: []
optional_depends: []
configure_options: []
build_steps: []
install_files:
  - "<pendiente: lo que la receta declare tras experimentar>"
metadata: {}
```

## Repositorios y calidad

Dirección acordada: repo oficial central de recetas, repos personales y de
terceros, prioridades entre ellos elegibles por el usuario, verificación de
hashes de fuentes, firmas criptográficas para repos y artefactos cuando
corresponda, pruebas automatizadas y compilaciones reproducibles cuando sea
viable, Git como herramienta de mantenimiento, alojamiento gratuito (GitHub o
Codeberg, sin obligación de plataforma concreta) y CI gratuita sin depender de
cuotas o servicios de pago.

Las recetas oficiales siguen controles estrictos de calidad.

## Pendientes de `src` (de una en una, con ejemplo práctico)

- Formato y sintaxis exacta de recetas declarativas.
- Diseño interno del resolvedor de dependencias.
- Aislamiento/sandbox de compilaciones.
- Instalaciones transaccionales y recuperación ante fallos.
- Formato de paquetes instalados y base de datos local.
- Política de ABI y reconstrucción de dependencias en cadena.
- Sistema de firmas y claves.
- Comportamiento de actualización: qué se actualiza, cuándo, y con qué rollback.

## Criterio de honestidad

No se afirmará que una función de `src` está implementada hasta que exista
evidencia en el código y pruebas que la respalden. Mientras tanto, este repo
es el registro de diseño de crag, no el producto terminado.
