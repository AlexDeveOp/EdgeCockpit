# Privacy

**English** | [Español](#privacidad)

EdgeCockpit has no analytics, advertising or update checks, and it connects to no server on the
Internet. The developer gets no data.

| Connection | When | What it carries |
|---|---|---|
| Star Citizen telemetry, `127.0.0.1:2942` by default, on your PC | While the game runs | The state of your ship and character, and the actions you trigger |
| The Stream Deck app, on your PC | While the plugin runs | The pictures of the keys and the keys you press |
| The panel, `127.0.0.1:2950`, on your PC | While its widget or editor is open | The same, for the panel's keys and dials |

**What it stores:** the Stream Deck app keeps your key and plugin settings. That includes the
telemetry passphrase if you enter it. Remove the plugin in the Stream Deck app to delete them.
The panel keeps its layout and settings in `%APPDATA%\EdgeCockpit`: delete that folder to remove them. A
layout that you export has your key settings, but not the passphrase.

**What it reads:** the list of running processes, to know whether the game is open, and the game's
profile, to read the telemetry passphrase. It never writes the passphrase to the log.

The Stream Deck app, Corsair iCUE and Star Citizen have their own privacy policies. For questions,
open an issue without private data.

## Privacidad

EdgeCockpit no tiene analíticas, publicidad ni búsqueda de actualizaciones, y no se conecta a ningún
servidor de Internet. El desarrollador no recibe ningún dato.

| Conexión | Cuándo | Qué lleva |
|---|---|---|
| Telemetría de Star Citizen, `127.0.0.1:2942` por defecto, en tu PC | Con el juego abierto | El estado de tu nave y tu personaje, y las acciones que tú lanzas |
| La app Stream Deck, en tu PC | Con el plugin en marcha | Las imágenes de las teclas y las teclas que pulsas |
| El panel, `127.0.0.1:2950`, en tu PC | Con su widget o su editor abiertos | Lo mismo, con las teclas y los diales del panel |

**Qué guarda:** la app Stream Deck guarda los ajustes de las teclas y del plugin, incluida la
contraseña de la telemetría si la escribes. Para borrarlos, quita el plugin en la app Stream Deck.
El panel guarda su distribución y sus ajustes en `%APPDATA%\EdgeCockpit`: borra esa carpeta para quitarlos.
Una distribución exportada lleva los ajustes de tus teclas, pero no la contraseña.

**Qué lee:** la lista de procesos, para saber si el juego está abierto, y el perfil del juego, para
leer la contraseña de la telemetría. Nunca escribe la contraseña en el registro.

La app Stream Deck, Corsair iCUE y Star Citizen tienen sus propias políticas de privacidad. Para
cualquier duda, abre un issue sin datos privados.
