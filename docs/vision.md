# Visión: por qué Hikaru OpenLive existe

> Este documento es el lugar para la opinión del proyecto. El
> [`README`](../README.md) describe qué es Hikaru OpenLive y cómo compilarlo;
> acá está el porqué. Las afirmaciones sobre terceros están enlazadas a su
> fuente cuando son verificables, y lo que es escenario futuro está marcado como
> tal.

## 1. El problema: no hay un DAW libre para tocar en vivo

Ableton Live y Bitwig Studio perfeccionaron el looping en tiempo real, el
lanzamiento de clips y el workflow de performance. En el mundo del software
libre no existía un equivalente: hay DAWs lineales excelentes, pero el
session view con clips, escenas y cuantización sigue siendo territorio
propietario.

Hikaru OpenLive nació para cubrir ese hueco: un DAW libre, modular y escrito en
Rust, con dos espacios de trabajo sobre el mismo motor — **OpenLive** para
performance y **OpenStudio** para composición lineal.

Bitwig no es el objetivo en sí mismo: es la referencia más completa de ese
workflow. Por eso la paridad con Bitwig Studio 5.3.13 se mide feature por
feature en [`docs/bitwig-parity/`](bitwig-parity/README.md). Es una métrica de
ingeniería, no una identidad.

### Lo que Hikaru no es

No es un crack, ni un loader, ni una skin, ni una forma de usar Bitwig sin
pagar. No comparte código con Bitwig ni con Ableton, no está afiliado a ninguna
de las dos empresas, y no distribuye binarios ni assets propietarios. Las
marcas pertenecen a sus dueños.

## 2. Ingeniería inversa: qué se hace y cómo

La ingeniería inversa de software propietario para interoperabilidad está
explícitamente aceptada en este proyecto. El método es:

1. Se estudia el comportamiento del programa sobre copias obtenidas legalmente.
2. Se documenta el comportamiento y los formatos en especificaciones propias.
3. Se implementa desde esas especificaciones, en Rust, sin enlazar ni copiar
   código propietario.

Herramientas y componentes:

- **[Ghidra](https://ghidra-sre.org/)** — suite de ingeniería inversa libre.
- **REA (Reverse Engineer Anything)** — pipeline propio de análisis sobre
  binarios, basado en OpenCode + Frida/Ghidra.
- **El puerto MCP de Hikaru OpenLive** — el puente que convierte código legacy
  cerrado (C/C++, JUCE, Steinberg SDK) en pseudocódigo legible que los agentes
  de IA pueden consumir.

El resultado verificable más claro hoy es el formato `.bwtemplate`: Hikaru lee y
exporta plantillas nativas de Bitwig Studio 5.1.7 porque el formato de cable
`BtWg` fue revertido y documentado. El detalle está en
[`bitwig-project-file/bwtemplate-btwg-implementation.md`](bitwig-parity/bitwig-project-file/bwtemplate-btwg-implementation.md).

Plugins propietarios analizados con este método incluyen Serum 1 y 2, reFX Nexus
y UZU (phaser espectral), entre otros instrumentos y efectos legacy escritos en
C/C++. El conocimiento obtenido se reimplementa como software libre en Rust, bajo
los mismos términos AGPLv3 del proyecto.

### El puerto MCP no es solo para ingeniería inversa

El puerto MCP conecta Hikaru OpenLive con agentes como OpenCode, Claude Code,
Cursor o cualquier CLI agéntica. Sirve para:

- desarrollo: analizar bugs, agregar features, refactorizar;
- análisis de crashes en plugins VST3/CLAP;
- producción musical asistida: por ejemplo, generar un proyecto `.opsf` con
  samples, clips de audio y clips MIDI ya ubicados.

La diferencia con los generadores de música por prompt es el control: un agente
que manipula el proyecto real puede editar cada nota y cada clip, en vez de
adivinar un audio final.

## 3. Hardware viejo y obsolescencia programada

Esta es una opinión del autor del proyecto, y está separada de las secciones
técnicas a propósito.

Bitwig Studio 6.0 exige **AVX2** como mínimo
([requisitos oficiales](https://bitwig.com/support/technical_support/system-requirements-1)).
Eso deja afuera procesadores que siguen siendo perfectamente capaces para un
DAW: un i3-3110M (Ivy Bridge, 2012) no tiene AVX2 y no puede ejecutar Bitwig 6,
aunque tenga RAM de sobra y una interfaz de audio decente.

Hikaru OpenLive no exige AVX ni AVX2 en el host. Corre en CPUs viejas y en CPUs
potentes por igual, porque el motor está escrito en Rust y no depende de una
instrucción vectorial específica para arrancar.

El problema de fondo no es AVX2 en particular, sino el modelo: cuando el
proveedor decide el piso de hardware, los usuarios no tienen voz ni alternativa.
Un requisito puede subir en cualquier versión futura.

**Escenario hipotético, no anuncio:** si una futura versión mayor de Bitwig
exigiera AVX-512, toda la línea AMD Ryzen con socket AM4 (Zen 1 a Zen 3) quedaría
sin soporte, aunque sean CPUs con años de vida útil por delante. No hay indicios
de que eso vaya a pasar; el punto es que, con software propietario, la decisión
no está en manos de quien compró la licencia.

Lo mismo aplica a la licencia: una licencia propietaria es un permiso sujeto a
términos que el proveedor puede cambiar entre versiones, no una copia que el
usuario controle. Con AGPLv3, el código y la posibilidad de compilarlo quedan
disponibles para siempre, en el hardware que el usuario elija.

## 4. IA como compilador de ideas

Parte del código de Hikaru OpenLive se escribe con asistencia de LLMs y agentes.
Eso no cambia la licencia ni la naturaleza del resultado: el proyecto es
**100% software libre bajo GNU AGPLv3**.

La AGPLv3 ya cubre los casos que importan:

1. Se puede usar, estudiar, modificar, redistribuir y comercializar.
2. Si se usa para un servicio en la nube, hay que publicar el código fuente de
   las modificaciones, como exige la sección 13.
3. La infraestructura privada del servidor no hace falta publicarla, pero
   cualquier cambio, wrapper, binding o adaptación del motor sí, bajo la misma
   licencia. La tivoización y el código cerrado en la nube no están permitidos.

Usar un LLM para traducir arquitectura y decisiones de diseño a Rust no cambia
ninguna de esas obligaciones. El debate sobre "AI slop" es un debate sobre
calidad, y la calidad se juzga con el código, los tests y el comportamiento del
programa, que están públicos.

## 5. La dirección

La estrella polar es una sola: un DAW libre que permita tocar en vivo con la
profundidad de un session view propietario, sin pedirle permiso a nadie para
compilarlo en la máquina que ya tenés.

Si querés ayudar a empujar en esa dirección, mirá la sección Contributing del
[README en inglés](../README.md#contributing) o la sección Contribuir del
[README en español](../README-ES.md#contribuir), y los issues abiertos.
