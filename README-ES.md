# Hikaru OpenLive

![Hikaru OpenLive](assets/hikaru-openlive-banner-1.png)

[![As seen on Open Source Alternatives](https://www.opensourcealternatives.to/badge-osa.svg)](https://www.opensourcealternatives.to)

**Un DAW modular y libre escrito en Rust para performance en vivo y composición.**
Alternativa FOSS e independiente a Ableton Live y Bitwig Studio. En desarrollo
activo.

[![License: AGPL v3](https://img.shields.io/badge/License-AGPLv3-blue.svg)](https://www.gnu.org/licenses/agpl-3.0)
[![Rust](https://img.shields.io/badge/rust-stable-orange.svg)](https://www.rust-lang.org)
[![Platform](https://img.shields.io/badge/platform-Linux%20%7C%20Windows-lightgrey.svg)](#soporte-de-plataformas)
[![GUI: egui 0.31 + wgpu 24.0.5 + naga 24.0.0 + WGSL](https://img.shields.io/badge/GUI-egui%200.31%20%2B%20wgpu%2024.0.5%20%2B%20naga%2024.0.0%20%2B%20WGSL-6E4AFF.svg)](https://github.com/emilk/egui)
[![Audio: CPAL](https://img.shields.io/badge/Audio-CPAL%200.18.2-green.svg)](https://github.com/RustAudio/cpal)

**2.24.0** · 746 features de Bitwig relevadas · 54% de paridad · 1 bug abierto

---

## Qué es Hikaru OpenLive

Hikaru OpenLive es un DAW independiente escrito en Rust, construido alrededor de
dos espacios de trabajo que comparten un único motor de audio en tiempo real:

- **OpenLive** — matriz de sesión y clip launcher para performance en vivo.
- **OpenStudio** — arreglador lineal para composición.

Cada espacio de trabajo tiene su propio formato de proyecto: `.oplf` para OpenLive
y `.opsf` para OpenStudio. Los dos crates de formato son LGPL-3.0-or-later, así
que otros DAWs pueden leer y escribir proyectos de Hikaru sin abrir el motor
AGPL.

El proyecto empezó como **Hikaru OpenStudio** y pasó a llamarse **Hikaru
OpenLive** cuando la performance en vivo se volvió el foco. OpenStudio no es una
aplicación aparte ni un build legacy: es el segundo espacio de trabajo del mismo
motor.

### Qué no es

Hikaru OpenLive **no** es un crack de Bitwig ni de Ableton, ni una skin, ni un
wrapper, ni una forma de correr software propietario sin pagarlo. No comparte
código con ninguno de los dos y no está afiliado, patrocinado ni respaldado por
Bitwig GmbH ni por Ableton AG.

### Qué significa "paridad con Bitwig"

Bitwig Studio 5.3.13 es nuestro **benchmark de paridad, no nuestra identidad**.
Estudiamos cómo se comportan sus flujos de trabajo, los escribimos como
especificaciones y después implementamos esas especificaciones desde cero en
Rust. El seguimiento vive en [`docs/bitwig-parity/`](docs/bitwig-parity/README.md),
con 746 features catalogadas en 30 áreas y un estado auditable para cada una.

Ese proceso es ingeniería inversa de verdad, y produce artefactos reales: Hikaru
puede leer y escribir archivos `.bwtemplate` nativos de Bitwig porque el formato
de cable `BtWg` fue revertido y documentado, no porque enlace código propietario.
Ver [`bwtemplate-btwg-implementation.md`](docs/bitwig-parity/bitwig-project-file/bwtemplate-btwg-implementation.md).

### En qué se diferencia

| | Bitwig Studio 6.x / Ableton | Hikaru OpenLive |
|---|---|---|
| Licencia | Propietaria | AGPL-3.0-or-later |
| Código fuente | Cerrado | Público, en Rust |
| CPU mínima | **AVX2 obligatorio desde Bitwig 6.0** ([fuente](https://bitwig.com/support/technical_support/system-requirements-1)) | **Sin requisito de AVX/AVX2**; corre en CPUs previas a Haswell, como un i3-3110M |
| Formatos de proyecto | Binarios propietarios | `.oplf` / `.opsf`, crates LGPL-3.0 |
| Interoperabilidad | N/A | Import/export nativo de `.bwtemplate` (BtWg 5.1.7) por RE documentada |
| Automatización por agentes y CLI | Ninguna | CLI nativa + puerto MCP |
| Dispositivos | Propietarios | OpenWavetable, OpenGrid, OpenPoly, OpenSpectral, OpenPhaser |

> El host en sí no exige AVX ni AVX2. Los plugins de terceros que se carguen en
> Hikaru pueden tener sus propios requisitos de CPU.

El argumento largo — por qué existe este proyecto, cómo se ve la obsolescencia
programada desde adentro y cómo se usa la ingeniería inversa acá — está en
[`docs/vision.md`](docs/vision.md).

---

## Estado

| | |
|---|---|
| Versión | 2.24.0 |
| Referencia de Bitwig | Studio 5.3.13, revisión 161983 |
| Features hechas | 402 / 746 (**54%**) |
| En progreso | 15 |
| Planeadas | 329 |
| Bugs abiertos | 1 |
| Última auditoría | 2026-11-22 |

<p align="center">
  <a href="docs/bitwig-parity/parity-detail.svg">
    <img src="docs/bitwig-parity/status.svg" width="680" alt="Treemap de paridad de features de Hikaru OpenLive contra Bitwig Studio 5.3.13">
  </a>
  <br>
  <sub>Hacé clic en la figura para abrir <a href="docs/bitwig-parity/parity-detail.svg">parity-detail.svg</a>, el póster que nombra cada feature hecha, en progreso y pendiente.</sub>
</p>

El catálogo es [`docs/bitwig-parity/features_bitwig.json`](docs/bitwig-parity/features_bitwig.json);
la evidencia está en la [auditoría de paridad](docs/bitwig-parity/bitwig-5.3.13-parity-audit.md).
Los dos SVG los regenera [`generate_status.py`](docs/bitwig-parity/generate_status.py)
en cada push a `main`.

---

## Capturas

| Matriz de sesión | OpenPoly |
|---|---|
| ![Matriz de sesión con clips de audio y panel de dispositivos](assets/screenshots/clip-launcher.png) | ![Rack de dispositivos OpenPoly](assets/screenshots/openpoly.png) |
| *Disparo de escenas, clips de audio y panel de dispositivos por pista.* | *Oscilador wavetable, filtro pasa-bajos, ADSR y note FX en un solo rack.* |
| **OpenGrid** | **Dashboard** |
| ![Patching modular con OpenGrid](assets/screenshots/opengrid.png) | ![Dashboard con selector de espacio de trabajo](assets/screenshots/dashboard.png) |
| *Patching modular a frecuencia de audio.* | *Cambio entre los espacios de trabajo OpenLive y OpenStudio.* |

---

## Características

- **Motor de audio sin bloqueos.** Hilo de tiempo real sobre CPAL, secuenciador
  sample-accurate, 960 PPQN, sin asignaciones dinámicas en el camino crítico y
  denormales aplanados.
- **OpenLive.** Matriz de sesión, escenas, disparo de clips cuantizado y una
  máquina de estados de clip gobernada desde el hilo de audio.
- **OpenStudio.** Arreglador lineal: línea de tiempo, edición de pistas y
  disposición de clips.
- **Dispositivos nativos.** OpenWavetable, OpenGrid, OpenPoly, OpenSpectral,
  OpenPhaser, más filtros, flanger, phaser, ADSR y note FX.
- **Host de plugins.** VST3 y CLAP.
- **Formatos de archivo.** `.oplf`, `.opsf`, `.bwtemplate` nativo de Bitwig e
  intercambio `DAWproject`.
- **UI por GPU.** egui 0.31 sobre wgpu 24.0.5 y Naga WGSL, con renderizado SDF
  instanciado.
- **CLI y MCP.** El mismo binario abre la GUI, inspecciona y valida archivos de
  proyecto, o levanta un servidor Model Context Protocol para agentes de IA.
- **Corre en hardware viejo.** Sin requisito de AVX ni AVX2 en el host.

---

## Arquitectura

```
+-------------------------------------------------------------------------------+
|                             hikaru_gui (egui + wgpu)                          |
|  [Matrix View]     [Playlist Arranger]       [Piano Roll & Velocity Lane]     |
|         │                   │                             │                   |
|         └───────────────────┴─────────────────────────────┘                   |
|                                     │                                         |
|                               AudioProxy                                      |
|                                     │                                         |
+─────────────────────────────────────┼─────────────────────────────────────────+
                                      │ Commands & Sync
+─────────────────────────────────────▼─────────────────────────────────────────+
|                        hikaru_audio_engine (Audio Thread)                     |
|  [Transport & Clock] ──► [Sequencer & Clips] ──► [Synth / Sampler / VST Node] |
|                                                        │                      |
|                                                  Master Output                |
+───────────────────────────────────────────────────────────────────────────────+
```

| Crate | Responsabilidad | Licencia |
|---|---|---|
| `hikaru_core`, `hikaru_transport`, `hikaru_sequencer`, `hikaru_midi` | Tipos de audio, reloj musical (960 PPQN), máquina de estados de clip, MIDI | AGPL-3.0-or-later |
| `hikaru_audio_engine`, `hikaru_dsp` | Mezcla en tiempo real, scheduling de voces, DSP | AGPL-3.0-or-later |
| `hikaru_plugin_host` | Host de VST3/CLAP | AGPL-3.0-or-later |
| `hikaru_gui`, `hikaru_render` | Interfaz egui + wgpu, renderer offscreen | AGPL-3.0-or-later |
| `hikaru_cli`, `hikaru_mcp`, `hikaru_mcp_port` | Consola, servidor MCP y puente para agentes | AGPL-3.0-or-later |
| `hikaru_project_file`, `hikaru_openlive_file`, `hikaru_openstudio_file` | Formatos `.oplf` / `.opsf` | LGPL-3.0-or-later |
| `hikaru_audio_drivers` | Drivers de audio | LGPL-3.0-or-later |

---

## Soporte de plataformas

| Plataforma | Estado | Notas |
|---|---|---|
| Linux x86_64 | Soportado | Plataforma de desarrollo |
| Windows x86_64 | Cross-compilado | Build GNU desde Linux, probado bajo Wine; se agradece testing nativo |
| macOS | Sin probar | Sin binarios ni CI |
| FreeBSD | Planeado | Bloqueado: no hay toolchain de cross-compilación práctico desde Linux; requiere host o VM FreeBSD |

---

## Compilar y ejecutar

### Linux (Debian/Ubuntu)

```bash
sudo apt update && sudo apt install -y build-essential pkg-config git \
    libasound2-dev libx11-dev libgl1-mesa-dev

git clone https://github.com/hikarucorporation/hikaru-openlive.git
cd hikaru-openlive
cargo run --release -p hikaru_gui
```

Sin argumentos el binario abre la GUI. Los caminos de CLI y MCP nunca inicializan
la ventana ni el motor de audio.

### Build de release

```bash
cargo build --release --bin hikaru_openlive
```

Para un build de release con símbolos de debug (misma velocidad, panics legibles):

```bash
cargo run --profile release-debug -p hikaru_gui
```

### Windows (cross-compilación desde Linux)

```bash
rustup target add x86_64-pc-windows-gnu
sudo apt update && sudo apt install gcc-mingw-w64-x86-64

cargo build --release --target x86_64-pc-windows-gnu -p hikaru_gui
```

El binario queda en `target/x86_64-pc-windows-gnu/release/hikaru_gui.exe` y se
puede probar con
`wine target/x86_64-pc-windows-gnu/release/hikaru_gui.exe`.

### Página de manual

```bash
make man-install-user        # usuario actual, sin root
sudo make man-install PREFIX=/usr
man hikaru_openlive
```

La página canónica es [`crates/hikaru_cli/man/hikaru_openlive.1`](crates/hikaru_cli/man/hikaru_openlive.1);
un test la mantiene sincronizada con la gramática real de la CLI.

---

## Línea de comandos

```bash
hikaru_openlive new set.oplf        # crear un proyecto
hikaru_openlive inspect set.oplf    # volcar la estructura como JSON
hikaru_openlive validate set.oplf   # validar un archivo de proyecto
hikaru_openlive mcp status          # inspeccionar el puerto MCP
```

Ver [`docs/hikaru-openlive-cli/`](docs/hikaru-openlive-cli/hikaru-openlive-cli-README.md)
y [`docs/hikaru-mcp-port/`](docs/hikaru-mcp-port/ESTADO-IMPLEMENTACION.md).

---

## Desarrollo

```bash
make help                              # todos los objetivos disponibles
cargo fmt --all                        # formateo
cargo clippy --workspace --all-targets # lints
cargo test --workspace                 # tests
make test                              # suite de tests de la CLI
python3 docs/bitwig-parity/generate_status.py --check  # paridad al día
```

`make status` regenera los SVG de paridad; `make status-watch` lo hace en cada
guardado del catálogo de features.

---

## Documentación

| Documento | Contenido |
|---|---|
| [`docs/bitwig-parity/`](docs/bitwig-parity/README.md) | Catálogo de features, auditoría y figuras de paridad |
| [`docs/bitwig-parity/bitwig-project-file/`](docs/bitwig-parity/bitwig-project-file/bwtemplate-btwg-implementation.md) | Ingeniería inversa de `.bwtemplate` y `BtWg` |
| [`docs/hikaru-project-files/`](docs/hikaru-project-files/hikaru-openlive-file/OPLF-README.md) | Formatos `.oplf` y `.opsf` |
| [`docs/hikaru-openlive-cli/`](docs/hikaru-openlive-cli/hikaru-openlive-cli-README.md) | Gramática y salida de la CLI |
| [`docs/hikaru-mcp-port/`](docs/hikaru-mcp-port/ESTADO-IMPLEMENTACION.md) | Arquitectura y estado del puerto MCP |
| [`docs/hikaru-plugin-host/`](docs/hikaru-plugin-host/README.md) | Host de VST3/CLAP |
| [`docs/hikaru-native-plugins/`](docs/hikaru-native-plugins/) | Documentación de dispositivos nativos |
| [`docs/hikaru-openlive-multiplayer/`](docs/hikaru-openlive-multiplayer/README.md) | Diseño del modo multijugador |
| [`docs/reverse-engineering/`](docs/reverse-engineering/) | Notas de ingeniería inversa |
| [`docs/vision.md`](docs/vision.md) | Por qué la paridad con Bitwig, hardware, IA y licencias |

---

## Contribuir

Los pull requests son bienvenidos: mapeo de controladores MIDI, soporte de
hardware, time-stretching en tiempo real y arreglos de bugs son las prioridades
actuales.

Aceptamos issues escritos por humanos o por agentes de IA. Si un agente te
ayudó a triagear, reproducir o arreglar algo, abrí el issue igual — sus logs y
propuestas sirven. Los issues escritos por humanos son igual de válidos.

- [Contribuyentes](https://github.com/hikarucorporation/hikaru-openlive/graphs/contributors)
- [Forks y derivados](https://github.com/hikarucorporation/hikaru-openlive/network/members)

---

## Créditos

- [PixelSoftwareStudios](https://github.com/PixelSoftwareStudios) por listar
  Hikaru OpenLive en [remade.wiki](https://remade.wiki/projects/hikaru-openlive/).
- [Lemon Studio](https://github.com/ItsAlphaNeon/Lemon-Studio) por los assets 3D
  de dispositivos (GPL-3.0-or-later).
- Hikaru Corporation, DTG y la comunidad de software libre.

[![Gráfico de historial de estrellas](https://api.star-history.com/svg?repos=hikarucorporation/hikaru-openlive&type=Date)](https://star-history.com/#hikarucorporation/hikaru-openlive&Date)

---

## Licencia

Hikaru OpenLive es software libre bajo la **GNU Affero General Public License
v3** (AGPL-3.0-or-later). Ver [`LICENSE`](LICENSE).

Los crates de formato de archivo y de drivers de audio (`hikaru_project_file`,
`hikaru_openlive_file`, `hikaru_openstudio_file`, `hikaru_audio_drivers`) son
**LGPL-3.0-or-later**, para que DAWs de terceros puedan usarlos sin abrir el
motor. Ver [`LICENSE-LGPL-3.0`](LICENSE-LGPL-3.0).

Los assets de terceros y los crates vendorizados conservan sus propias licencias.
El mapa completo está en [`docs/licencias.md`](docs/licencias.md).
