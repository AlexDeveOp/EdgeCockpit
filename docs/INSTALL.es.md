# Instalar y configurar EdgeCockpit

[English](INSTALL.md) | **Español**

Elige qué quieres en la Xeneon Edge. Puedes tener las dos cosas.

| | Teclas | Diales y barra táctil | Lo muestra |
|---|---|---|---|
| **Perfil 8x4** | 32 | No | El widget Stream Deck de iCUE |
| **Panel** | 36 | 6 | El widget EdgeCockpit |

## 1. Antes de empezar

- Windows 10 o posterior, y Star Citizen.
- La [app Stream Deck](https://www.elgato.com/downloads) 7.1 o posterior. No hace falta tener un Stream
  Deck, pero la app tiene que estar abierta: es la que ejecuta el plugin.
- [Corsair iCUE](https://www.corsair.com/icue) 5.54 o posterior.

## 2. Activa la telemetría en el juego

En Star Citizen, abre **Options > Comms, FOIP, VR & Head Tracking** y activa la telemetría del juego y sus
acciones. O cierra el juego y añade estas líneas a `user.cfg`, en la carpeta de la versión que juegas
(por ejemplo `StarCitizen\LIVE`); si el fichero no existe, créalo:

```
server.game.telemetry.enabled = 1
server.game.telemetry.trigger.actions.enabled = 1
```

Sin la segunda línea, las teclas muestran datos pero no pueden enviar acciones.

## 3. Instala el plugin

1. Descarga `EdgeCockpit.streamDeckPlugin` de
   [Releases](https://github.com/AlexDeveOp/EdgeCockpit/releases) o
   [compílalo](../README.es.md#compilar).
2. Opcional: [verifica la descarga](../SECURITY.md#verify-a-download).
3. Abre el fichero y acepta la instalación en la app Stream Deck.

Se instala junto al plugin oficial StarDeck.

## 4a. El perfil 8x4

1. En iCUE, pon el widget **Stream Deck** en la Xeneon Edge en tamaño **L** o **XL**.
2. En la app Stream Deck, elige ese dispositivo arriba y arrastra a él cualquier tecla de EdgeCockpit.
3. Selecciona la tecla, abre **Global Plugin Settings > Profiles** y pulsa **Install** junto a
   *EdgeCockpit profiles*. Acepta el perfil en la app.

Si el plugin oficial StarDeck también cambia las páginas de ese dispositivo, apaga allí su cambio
automático para que no compitan.

## 4b. El panel

1. Descarga `EdgeCockpit.icuewidget` de Releases.
2. En iCUE, abre los widgets de la Xeneon Edge, pulsa el **+** de encima de la lista y elige el fichero.
3. Colócalo en tamaño **L** o **XL**. Si iCUE lo pregunta, permite la conexión a `localhost`.

La primera vez tarda unos segundos en arrancar.

### Aspecto

Selecciona el widget en iCUE para cambiar:

- **Disposición:** pantallas de los diales al lado o debajo de las teclas, y **Mover con el dedo**:
  arrastra una tecla o una pantalla sobre otra para intercambiarlas. Apágalo para jugar.
- **Fondo del widget:** color, imagen o vídeo. Con opacidad 0 se ve el fondo de pantalla de la Xeneon.
- **Teclas y diales:** colores, opacidad y bordes.

### Editor

![El editor: el panel a la izquierda y los ajustes del dial elegido a la derecha](images/editor.png)

En el mismo PC, abre <http://localhost:2950/?edit> en un navegador.

- Haz clic en una tecla o en un dial para elegir su acción y sus ajustes. Arrastra uno sobre otro para
  intercambiarlos.
- **Exportar** guarda tu distribución en un fichero e **Importar** carga una. También sirven las hechas
  con las acciones del plugin oficial.
- **Volver al original** recupera la primera distribución. Al importar o volver al original se guarda una
  copia de la actual en `%APPDATA%\EdgeCockpit`.
- La última lista cambia el idioma: Automático, Español o English. Los textos de las teclas y los ajustes
  de cada acción están en inglés.

### Diales

Desliza sobre la barra para girar el dial, tócala para un toque y mantenla para un toque largo. Los
botones giran (`‹` `›`) y pulsan (`●`) el dial.

## Si algo no funciona

| Ves | Qué hacer |
|---|---|
| **OFFLINE** en las teclas | El juego no está abierto o tiene la telemetría apagada: mira el paso 2, en la carpeta de la versión que juegas. |
| **STALE** | El juego no está enviando datos: pasa en los menús y al cargar. |
| Datos, pero las teclas no hacen nada en el juego | Activa las acciones de la telemetría (paso 2). Muchas solo funcionan en el asiento o el modo adecuados. |
| Se rechaza la conexión | Escribe la contraseña de la telemetría, que está en las opciones del juego, en **Global Plugin Settings**. El panel y tu Stream Deck tienen cada uno la suya. |
| DEBUG OFF en la tecla Game | Necesita la línea `server.game.telemetry.debug.displayinfo = 1` en `user.cfg`. |
| El widget pide abrir la app Stream Deck | Ábrela y comprueba que EdgeCockpit está instalado. Puede que otro programa use el puerto 2950; el panel arranca como mucho 15 segundos después de que quede libre. |
| Stream Deck pide instalar un perfil cada vez que entras o sales de una nave | Lo pide el plugin oficial StarDeck, si rechazaste su perfil. En una tecla suya, abre **Global Plugin Settings > Profiles** y desmarca ese dispositivo, o apaga **Auto switch**. |
| El widget solo ofrece el tamaño S o M | Otro widget ocupa el hueco de al lado: muévelo o quítalo. |

¿Sigue sin ir? [Abre un issue](https://github.com/AlexDeveOp/EdgeCockpit/issues/new/choose), sin tu
contraseña ni otros datos privados.

## Actualizar o desinstalar

- **Actualizar:** abre el nuevo `.streamDeckPlugin` e importa el nuevo widget, si lo hay. Tu distribución
  se conserva.
- **Desinstalar:** quita el plugin en la app Stream Deck y el widget en iCUE. Borra
  `%APPDATA%\EdgeCockpit` para quitar también la distribución del panel.
