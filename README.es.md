# EdgeCockpit

[English](README.md) | **Español**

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

Se instala junto al plugin oficial y no lo sustituye.

## Estado

En desarrollo. Todavía no hay versiones publicadas.

- [x] Perfil de 8x4 para la Xeneon Edge
- [ ] Seis diales con su barra táctil en la Xeneon Edge, con widget de iCUE y editor propios
- [ ] Interfaz en español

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

Si usas Stream Deck Mobile en un teléfono, usa el plugin oficial: este fork cambia ese perfil.

## Tú tienes el control

Una tecla o un dial solo envía una acción cuando lo pulsas o lo giras. La telemetría cambia lo que
muestra una tecla y la página abierta, y nunca envía una acción. Los datos que usa están en
[PRIVACY.md](PRIVACY.md).

## Compilar

Necesitas Rust 1.95 o posterior, las Visual Studio Build Tools con «Desarrollo para el escritorio con
C++» y [protoc](https://github.com/protocolbuffers/protobuf/releases) en el `PATH`. En Git Bash:

```bash
source scripts/env.sh
bash scripts/setup.sh      # una vez, después de clonar
cargo test --workspace
cargo xtask package        # crea dist/EdgeCockpit.streamDeckPlugin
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
