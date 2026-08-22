# Raycasting Maze

Juego de laberintos en primera persona desarrollado en Rust con raylib. El proyecto implementa un ray caster clásico con software rendering sobre un framebuffer propio, texturas, niveles, sprites, audio e interfaz de menús.

## Descripción

Raycasting Maze es un proyecto académico de Gráficas por Computadora inspirado en los ray casters clásicos. Los laberintos se cargan desde archivos de texto y se renderizan en una vista pseudo-3D usando raycasting con DDA, corrección fish-eye y proyección por columnas. El juego incluye cinco niveles, texturas por ambiente, floor casting, sprites de salida, audio, menús y soporte para teclado/mouse y mando. La estética del juego está inspirada en el videojuego de Mojang Studios, Minecraft.

## Funcionalidades

- Raycasting con DDA.
- Proyección pseudo-3D por columnas.
- Corrección fish-eye.
- Paredes texturizadas por nivel.
- Floor casting con texturas de suelo.
- Diferentes tipos de pared.
- Cinco niveles: Overworld, Cave, Ancient City, Nether y End.
- Color de cielo e iluminación ambiental distinta por nivel.
- Movimiento del jugador con colisiones.
- Cámara horizontal con mouse.
- Vista 2D de depuración con TAB.
- Minimapa en la vista 3D.
- Contador de FPS en pantalla.
- Sprites de salida colocados en el mundo.
- Sprites animados para portales.
- Música de fondo y efectos de sonido.
- Menú principal.
- Selección de nivel.
- Pantalla de controles.
- Pantalla de nivel completado.
- Progresión entre niveles.
- Pantalla final de victoria.
- Soporte para mando/gamepad mediante la API genérica de raylib.

## Controles

### Teclado y mouse

| Acción | Control |
| --- | --- |
| Avanzar | W |
| Retroceder | S |
| Movimiento lateral izquierdo | A |
| Movimiento lateral derecho | D |
| Girar cámara | Movimiento horizontal del mouse |
| Alternar vista 3D / 2D | TAB |
| Volver/cancelar en menús | ESC |

### Mando

El mando se maneja con la API genérica de gamepads de raylib. El juego revisa el gamepad principal en el índice `0`.

| Acción | Control |
| --- | --- |
| Movimiento | Stick izquierdo |
| Girar cámara | Stick derecho horizontal |
| Alternar vista 3D / 2D | Triangle / botón superior |
| Aceptar en menús | Cross / botón inferior |
| Volver en menús | Circle / botón derecho |
| Navegar menús | Stick izquierdo arriba/abajo o D-pad |

El teclado, mouse y mando pueden usarse en paralelo.

## Niveles

El juego contiene cinco niveles en este orden:

1. Overworld
2. Cave
3. Ancient City
4. Nether
5. End

Cada nivel utiliza un mapa diferente, texturas propias, ambientación visual distinta y una salida específica. Al completar un nivel se muestra una pantalla de continuación; al completar End se muestra la pantalla final de victoria.

## Tecnologías

- Rust
- raylib / raylib-rs
- Framebuffer propio
- Software rendering

Dependencia principal en `Cargo.toml`:

```toml
raylib = { version = "6.0.0", features = ["SUPPORT_IMAGE_GENERATION"] }
```

## Ejecución

Con Rust y Cargo instalados:

```bash
git clone https://github.com/xPat95/raycasting-maze.git
cd raycasting-maze
cargo run
```

## Estructura del proyecto

- `main.rs`: inicializa raylib, recursos principales, estados del juego y render loop.
- `framebuffer.rs`: framebuffer propio y operaciones básicas de dibujo por software.
- `maze.rs`: carga y representación interna de laberintos.
- `level.rs`: configuración y carga de los niveles.
- `player.rs`: estado del jugador, movimiento, cámara y colisiones.
- `input.rs`: lectura de gamepad, deadzone y mapeo de botones/ejes.
- `caster.rs`: raycasting con DDA e información de intersección.
- `renderer.rs`: renderizado 2D, renderizado pseudo-3D, paredes y suelo.
- `textures.rs`: carga y muestreo de texturas de paredes y suelo.
- `sprites.rs`: composición, animación y renderizado de sprites de salida.
- `minimap.rs`: minimapa mostrado sobre la vista 3D.
- `audio.rs`: música de fondo y efectos de sonido.
- `ui.rs`: pantallas de menú, botones y navegación de interfaz.
- `game_state.rs`: estados principales del juego.

## Video de demostración

[Ver video de demostración](https://youtu.be/eTiWXcucGpk)

## Assets

El proyecto utiliza assets visuales y sonoros organizados en `assets/`. Algunos recursos tienen una estética inspirada en Minecraft y se usan con fines académicos dentro del proyecto.

## Enfoque académico

Este proyecto trabaja conceptos de Gráficas por Computadora como framebuffer, rasterización, raycasting, proyección en perspectiva, corrección fish-eye, manejo de texturas, sprites, render loop, entrada de usuario y composición básica de escenas.
