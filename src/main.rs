mod caster;
mod framebuffer;
mod maze;
mod minimap;
mod player;
mod renderer;
mod textures;

use framebuffer::Framebuffer;
use maze::Maze;
use minimap::draw_minimap;
use player::{update_player, Player};
use raylib::prelude::*;
use renderer::{render_maze_2d, render_maze_3d, RAY_COUNT};
use textures::{FloorTexture, WallTextures, FLOOR_TEXTURE_PATH, WALL_TEXTURE_PATH};

pub const WINDOW_WIDTH: i32 = 760;
const WINDOW_HEIGHT: i32 = 440;

#[derive(Clone, Copy)]
enum ViewMode {
    TwoD,
    ThreeD,
}

fn main() -> Result<(), String> {
    let maze = Maze::load_from_file("assets/laberinto.txt")?;
    let mut player = Player::new(
        maze.player_start.0 as f32 + 0.5,
        maze.player_start.1 as f32 + 0.5,
    );
    let mut view_mode = ViewMode::ThreeD;
    let cell_size = (WINDOW_WIDTH as usize / maze.width).min(WINDOW_HEIGHT as usize / maze.height);
    let framebuffer_width = maze.width * cell_size;
    let framebuffer_height = maze.height * cell_size;
    let mut framebuffer = Framebuffer::new(framebuffer_width, framebuffer_height);

    let (mut rl, thread) = raylib::init()
        .size(WINDOW_WIDTH, WINDOW_HEIGHT)
        .title("Raycasting Maze - Vista 2D")
        .build();

    rl.set_target_fps(60);
    rl.disable_cursor();

    let image = Image::gen_image_color(
        framebuffer.width as i32,
        framebuffer.height as i32,
        Color::BLACK,
    );
    let mut texture = rl
        .load_texture_from_image(&thread, &image)
        .map_err(|error| format!("No se pudo crear la textura del framebuffer: {error}"))?;
    let wall_textures = WallTextures::load(WALL_TEXTURE_PATH)?;
    let floor_texture = FloorTexture::load(FLOOR_TEXTURE_PATH)?;

    println!("Laberinto cargado: {}x{}", maze.width, maze.height);
    println!("Inicio del jugador: {:?}", maze.player_start);
    println!("Meta: {:?}", maze.goal);
    println!("Tipos de pared encontrados: {:?}", maze.wall_types());
    println!("Tamano de celda: {}x{} pixeles", cell_size, cell_size);
    println!("FOV preparado: {} grados", player.fov.to_degrees());
    println!("Rayos lanzados: {RAY_COUNT}");
    println!("TAB: alternar entre vista 2D y 3D");

    while !rl.window_should_close() {
        let dt = rl.get_frame_time();
        update_player(&mut player, &maze, &rl, dt);

        if rl.is_key_pressed(KeyboardKey::KEY_TAB) {
            view_mode = match view_mode {
                ViewMode::TwoD => ViewMode::ThreeD,
                ViewMode::ThreeD => ViewMode::TwoD,
            };
        }

        match view_mode {
            ViewMode::TwoD => render_maze_2d(&maze, &player, &mut framebuffer, cell_size),
            ViewMode::ThreeD => render_maze_3d(
                &maze,
                &player,
                &mut framebuffer,
                &wall_textures,
                &floor_texture,
            ),
        }

        texture
            .update_texture(framebuffer.pixels())
            .map_err(|error| format!("No se pudo actualizar el framebuffer: {error}"))?;

        let mut d = rl.begin_drawing(&thread);
        d.clear_background(Color::BLACK);
        d.draw_texture(&texture, 0, 0, Color::WHITE);

        if let ViewMode::ThreeD = view_mode {
            draw_minimap(&mut d, &maze, &player);
        }

        d.draw_text(&format!("FPS: {}", d.get_fps()), 10, 10, 20, Color::WHITE);
    }

    Ok(())
}
