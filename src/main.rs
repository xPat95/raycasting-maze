mod audio;
mod caster;
mod framebuffer;
mod level;
mod maze;
mod minimap;
mod player;
mod renderer;
mod sprites;
mod textures;

use audio::GameAudio;
use level::{load_level, LoadedLevel};
use minimap::draw_minimap;
use player::update_player;
use raylib::prelude::*;
use renderer::{render_maze_2d, render_maze_3d, RAY_COUNT};
use sprites::ExitSprites;

pub const WINDOW_WIDTH: i32 = 760;
pub const WINDOW_HEIGHT: i32 = 440;

#[derive(Clone, Copy)]
enum ViewMode {
    TwoD,
    ThreeD,
}

fn main() -> Result<(), String> {
    let mut level = load_level(0)?;
    let mut view_mode = ViewMode::ThreeD;

    let (mut rl, thread) = raylib::init()
        .size(WINDOW_WIDTH, WINDOW_HEIGHT)
        .title("Raycasting Maze - Vista 2D")
        .build();

    rl.set_target_fps(60);
    rl.disable_cursor();

    let audio_device = RaylibAudio::init_audio_device()
        .map_err(|error| format!("No se pudo inicializar el audio: {error}"))?;
    let mut game_audio = GameAudio::load(&audio_device)?;
    let mut exit_sprites = ExitSprites::load()?;

    let mut texture = create_framebuffer_texture(&mut rl, &thread, &level)?;

    print_level_info(&level);
    println!("Rayos lanzados: {RAY_COUNT}");
    println!(
        "Frames del portal Nether: {}",
        exit_sprites.nether_portal_frame_count()
    );
    println!("TAB: alternar entre vista 2D y 3D");
    println!("1-5: cambiar nivel temporalmente");

    while !rl.window_should_close() {
        let dt = rl.get_frame_time();
        game_audio.update(dt);

        let player_moved = update_player(&mut level.player, &level.maze, &rl, dt);
        game_audio.play_steps_if_moved(player_moved);
        game_audio.update_portal_sound(distance_to_goal(&level));
        exit_sprites.update(dt);

        let _goal_reached = level.reached_goal();
        let _next_level = level.next_level_index();

        if rl.is_key_pressed(KeyboardKey::KEY_TAB) {
            view_mode = match view_mode {
                ViewMode::TwoD => ViewMode::ThreeD,
                ViewMode::ThreeD => ViewMode::TwoD,
            };
        }

        if let Some(level_index) = selected_level_index(&rl) {
            level = load_level(level_index)?;
            texture = create_framebuffer_texture(&mut rl, &thread, &level)?;
            print_level_info(&level);
        }

        match view_mode {
            ViewMode::TwoD => render_maze_2d(
                &level.maze,
                &level.player,
                &mut level.framebuffer,
                level.cell_size,
            ),
            ViewMode::ThreeD => render_maze_3d(
                &level.maze,
                &level.player,
                &mut level.framebuffer,
                &level.wall_textures,
                &level.floor_texture,
                &exit_sprites,
                level.info.exit_type,
            ),
        }

        texture
            .update_texture(level.framebuffer.pixels())
            .map_err(|error| format!("No se pudo actualizar el framebuffer: {error}"))?;

        let mut d = rl.begin_drawing(&thread);
        d.clear_background(Color::BLACK);
        d.draw_texture(&texture, 0, 0, Color::WHITE);

        if let ViewMode::ThreeD = view_mode {
            draw_minimap(&mut d, &level.maze, &level.player);
        }

        d.draw_text(&format!("FPS: {}", d.get_fps()), 10, 10, 20, Color::WHITE);
    }

    Ok(())
}

fn distance_to_goal(level: &LoadedLevel) -> f32 {
    let goal_x = level.maze.goal.0 as f32 + 0.5;
    let goal_y = level.maze.goal.1 as f32 + 0.5;
    let dx = goal_x - level.player.x;
    let dy = goal_y - level.player.y;

    (dx * dx + dy * dy).sqrt()
}

fn create_framebuffer_texture(
    rl: &mut RaylibHandle,
    thread: &RaylibThread,
    level: &LoadedLevel,
) -> Result<Texture2D, String> {
    let image = Image::gen_image_color(
        level.framebuffer.width as i32,
        level.framebuffer.height as i32,
        Color::BLACK,
    );

    rl.load_texture_from_image(thread, &image)
        .map_err(|error| format!("No se pudo crear la textura del framebuffer: {error}"))
}

fn selected_level_index(rl: &RaylibHandle) -> Option<usize> {
    if rl.is_key_pressed(KeyboardKey::KEY_ONE) {
        Some(0)
    } else if rl.is_key_pressed(KeyboardKey::KEY_TWO) {
        Some(1)
    } else if rl.is_key_pressed(KeyboardKey::KEY_THREE) {
        Some(2)
    } else if rl.is_key_pressed(KeyboardKey::KEY_FOUR) {
        Some(3)
    } else if rl.is_key_pressed(KeyboardKey::KEY_FIVE) {
        Some(4)
    } else {
        None
    }
}

fn print_level_info(level: &LoadedLevel) {
    println!("Nivel cargado: {}", level.info.name);
    println!(
        "Laberinto cargado: {}x{}",
        level.maze.width, level.maze.height
    );
    println!("Inicio del jugador: {:?}", level.maze.player_start);
    println!("Meta: {:?}", level.maze.goal);
    println!("Tipos de pared encontrados: {:?}", level.maze.wall_types());
    println!(
        "Tamano de celda: {}x{} pixeles",
        level.cell_size, level.cell_size
    );
    println!("FOV preparado: {} grados", level.player.fov.to_degrees());
}
