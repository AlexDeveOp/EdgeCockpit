# EdgeCockpit

[English](README.md) | **Español**

[![CI](https://github.com/AlexDeveOp/EdgeCockpit/actions/workflows/ci.yml/badge.svg)](https://github.com/AlexDeveOp/EdgeCockpit/actions/workflows/ci.yml)
[![OpenSSF Scorecard](https://api.scorecard.dev/projects/github.com/AlexDeveOp/EdgeCockpit/badge)](https://scorecard.dev/viewer/?uri=github.com/AlexDeveOp/EdgeCockpit)

Un plugin de Elgato Stream Deck para Star Citizen que aprovecha toda la **Corsair Xeneon Edge**. Es un
fork de [StarDeck](https://github.com/cig-oss/sc-stardeck-plugin), de Cloud Imperium Games.

> Este proyecto no es oficial y es independiente. Ni Roberts Space Industries ni Cloud Imperium Games
> lo respaldan ni le dan soporte.

## Por qué

El widget Stream Deck de Corsair iCUE es un dispositivo virtual que se identifica como *Stream Deck
Mobile*. Por eso StarDeck le da el perfil de móvil, de 5x3, aunque el widget tiene 8x4 teclas en los
tamaños L y XL. EdgeCockpit le da la distribución completa de 8x4: las nueve páginas (Piloto, Nave,
Armas, IFCS, A pie, Social, Minería, Salvage y Escáner), las carpetas de emotes y el cambio
automático de página.

Además añade un **panel**: un Stream Deck + XL virtual con 36 teclas y seis diales con su barra táctil,
que el widget Stream Deck de iCUE no puede mostrar. Tiene su propio widget de iCUE y un editor.

Se instala junto al plugin oficial y no lo sustituye.

## Estado

En desarrollo: la 0.1.0 es la primera versión. Descárgala de
[Releases](https://github.com/AlexDeveOp/EdgeCockpit/releases).

- [x] Perfil de 8x4 para la Xeneon Edge
- [x] Panel con 36 teclas y seis diales, con widget de iCUE y editor propios
- [x] Panel, editor y widget en español e inglés
- [ ] Textos de las teclas y ajustes de las acciones en español

## Instalación

Sigue la **[guía de instalación y configuración](docs/INSTALL.es.md)**: telemetría, plugin, widget, editor y qué
hacer si algo falla.

## Requisitos

- Windows 10 o posterior.
- La app Stream Deck 7.1 o posterior. No hace falta tener un Stream Deck.
- Corsair iCUE con su widget Stream Deck en tamaño L o XL, para la Xeneon Edge.
- Star Citizen con la telemetría activada: **Options > Comms, FOIP, VR & Head Tracking**, o estas
  líneas en el fichero `user.cfg` de la carpeta del juego:

  ```
  server.game.telemetry.enabled = 1
  server.game.telemetry.trigger.actions.enabled = 1
  ```

El plugin lee la contraseña de la telemetría de tu perfil del juego. También puedes escribirla en
**Global Plugin Settings**, en cualquier tecla de EdgeCockpit.

## El panel

El plugin sirve el panel en tu PC, en `http://localhost:2950`. Solo pueden usarlo los programas de tu PC.

- **En la Xeneon Edge:** importa `EdgeCockpit.icuewidget` en iCUE con el **+** de encima de la lista de
  widgets y colócalo en tamaño L o XL. En sus ajustes eliges el fondo, los colores, dónde van las
  pantallas de los diales y si se pueden mover las cosas con el dedo.
- **Editor:** abre [http://localhost:2950/?edit](http://localhost:2950/?edit) en un navegador para
  cambiar, intercambiar o vaciar teclas y diales. También puedes exportar e importar distribuciones y
  elegir el idioma.

Desliza sobre la barra para girar un dial, tócala para un toque y mantenla para un toque largo. Los
botones giran y pulsan el dial. La distribución se guarda en `%APPDATA%\EdgeCockpit`, aparte de las
teclas de tu Stream Deck, y el panel tiene sus propios ajustes globales. Para usar otro puerto, define la
variable de entorno `EDGECOCKPIT_PANEL_PORT`; con `0` se apaga el panel. El widget solo funciona con el
puerto 2950.

Si usas Stream Deck Mobile en un teléfono, usa el plugin oficial: este fork cambia ese perfil.

## Tú tienes el control

Una tecla o un dial solo envía una acción cuando lo pulsas o lo giras. La telemetría cambia lo que
muestra una tecla y la página abierta, y nunca envía una acción. Los datos que usa están en
[PRIVACY.md](PRIVACY.md).

Ayuda y normas: [seguridad](SECURITY.md) · [colaborar](CONTRIBUTING.md) · [cambios](CHANGELOG.md) ·
[avisar de un problema](https://github.com/AlexDeveOp/EdgeCockpit/issues)

## Compilar

Necesitas Rust 1.95 o posterior, las Visual Studio Build Tools con «Desarrollo para el escritorio con
C++» y [protoc](https://github.com/protocolbuffers/protobuf/releases) en el `PATH`. En Git Bash:

```bash
source scripts/env.sh
bash scripts/setup.sh      # una vez, después de clonar
cargo test --workspace
cargo xtask package        # crea dist/EdgeCockpit.streamDeckPlugin
npx icuewidget-cli package widget/EdgeCockpit   # crea el widget de iCUE
```

[docs/UPSTREAM-README.md](docs/UPSTREAM-README.md) es el README de StarDeck v1.0.1 (en inglés). Explica
las teclas, las herramientas y el código, que este fork conserva.

## Cambios respecto a StarDeck

Basado en StarDeck v1.0.1. [CHANGELOG.md](CHANGELOG.md) recoge todos los cambios.

## Licencia

El código de EdgeCockpit está disponible, es gratuito y solo para uso no comercial con Star Citizen,
según los [Star Citizen Developer Terms and Licence](LICENSE). Los iconos de Star Citizen y la fuente
de CIG tienen [su propia licencia](tools/sc-icons/LICENSE.md). Las fuentes y bibliotecas de terceros
conservan la suya: [NOTICE](NOTICE) y [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).

Star Citizen y StarDeck son marcas de Cloud Imperium Games. Corsair, iCUE, Elgato y Stream Deck son
marcas de Corsair. Se nombran solo para indicar la compatibilidad.
