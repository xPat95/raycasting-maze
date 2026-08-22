mod audio;
mod caster;
mod framebuffer;
mod game_state;
mod input;
mod level;
mod maze;
mod minimap;
mod player;
mod renderer;
mod sprites;
mod textures;
mod ui;

use audio::GameAudio;
use game_state::GameState;
use input::GamepadInput;
use level::{load_level, LoadedLevel};
use minimap::draw_minimap;
use player::update_player;
use raylib::prelude::*;
use renderer::{render_maze_2d, render_maze_3d, RAY_COUNT};
use sprites::ExitSprites;
use ui::UiAction;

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
    let mut game_state = GameState::MainMenu;
    let mut gameplay_cursor = false;
    let mut gamepad_input = GamepadInput::new();
    let mut selected_button = 0;

    let (mut rl, thread) = raylib::init()
        .size(WINDOW_WIDTH, WINDOW_HEIGHT)
        .title("Raycasting Maze - Vista 2D")
        .build();

    rl.set_target_fps(60);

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
        gamepad_input.update(&rl);
        game_audio.update(dt);
        exit_sprites.update(dt);
        sync_cursor(&mut rl, game_state, &mut gameplay_cursor);

        if matches!(game_state, GameState::LevelSelect | GameState::Controls)
            && (rl.is_key_pressed(KeyboardKey::KEY_ESCAPE) || gamepad_input.cancel_pressed)
        {
            game_state = GameState::MainMenu;
            selected_button = 0;
        }

        if matches!(game_state, GameState::LevelComplete | GameState::Victory)
            && (rl.is_key_pressed(KeyboardKey::KEY_ESCAPE) || gamepad_input.cancel_pressed)
        {
            game_state = GameState::MainMenu;
            selected_button = 0;
            game_audio.stop_portal_sound();
        }

        if game_state == GameState::Playing {
            let player_moved =
                update_player(&mut level.player, &level.maze, &rl, &gamepad_input, dt);
            game_audio.play_steps_if_moved(player_moved);
            game_audio.update_portal_sound(distance_to_goal(&level));

            if level.reached_goal() {
                game_audio.stop_portal_sound();
                game_audio.play_levelup();
                game_state = if level.next_level_index().is_some() {
                    GameState::LevelComplete
                } else {
                    GameState::Victory
                };
                sync_cursor(&mut rl, game_state, &mut gameplay_cursor);
            }

            if rl.is_key_pressed(KeyboardKey::KEY_TAB) || gamepad_input.toggle_view_pressed {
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
        }

        let mut ui_action = UiAction::None;

        if game_state == GameState::Playing {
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
                    level.info.visuals,
                ),
            }

            texture
                .update_texture(level.framebuffer.pixels())
                .map_err(|error| format!("No se pudo actualizar el framebuffer: {error}"))?;
        }

        {
            let mut d = rl.begin_drawing(&thread);

            match game_state {
                GameState::MainMenu => {
                    ui_action = ui::draw_main_menu(&mut d, &mut selected_button, &gamepad_input);
                }
                GameState::LevelSelect => {
                    ui_action = ui::draw_level_select(&mut d, &mut selected_button, &gamepad_input);
                }
                GameState::Controls => {
                    ui_action = ui::draw_controls(&mut d, &mut selected_button, &gamepad_input);
                }
                GameState::LevelComplete => {
                    ui_action = ui::draw_level_complete(
                        &mut d,
                        &level,
                        &mut selected_button,
                        &gamepad_input,
                    );
                }
                GameState::Victory => {
                    ui_action = ui::draw_victory(&mut d, &mut selected_button, &gamepad_input);
                }
                GameState::Playing => {
                    d.clear_background(Color::BLACK);
                    d.draw_texture(&texture, 0, 0, Color::WHITE);

                    if let ViewMode::ThreeD = view_mode {
                        draw_minimap(&mut d, &level.maze, &level.player);
                    }

                    d.draw_text(&format!("FPS: {}", d.get_fps()), 10, 10, 20, Color::WHITE);
                }
            }
        }

        let should_quit = handle_ui_action(
            ui_action,
            &mut level,
            &mut texture,
            &mut rl,
            &thread,
            &mut game_state,
            &mut view_mode,
            &mut selected_button,
            &game_audio,
        )?;
        sync_cursor(&mut rl, game_state, &mut gameplay_cursor);

        if should_quit {
            break;
        }
    }

    Ok(())
}

fn handle_ui_action(
    action: UiAction,
    level: &mut LoadedLevel,
    texture: &mut Texture2D,
    rl: &mut RaylibHandle,
    thread: &RaylibThread,
    game_state: &mut GameState,
    view_mode: &mut ViewMode,
    selected_button: &mut usize,
    game_audio: &GameAudio,
) -> Result<bool, String> {
    match action {
        UiAction::None => {}
        UiAction::Play => {
            game_audio.play_select();
            load_level_for_playing(0, level, texture, rl, thread, view_mode)?;
            *game_state = GameState::Playing;
            *selected_button = 0;
        }
        UiAction::LevelSelect => {
            game_audio.play_select();
            *game_state = GameState::LevelSelect;
            *selected_button = 0;
        }
        UiAction::Controls => {
            game_audio.play_select();
            *game_state = GameState::Controls;
            *selected_button = 0;
        }
        UiAction::StartLevel(index) => {
            game_audio.play_select();
            load_level_for_playing(index, level, texture, rl, thread, view_mode)?;
            *game_state = GameState::Playing;
            *selected_button = 0;
        }
        UiAction::BackToMain => {
            game_audio.play_select();
            game_audio.stop_portal_sound();
            *game_state = GameState::MainMenu;
            *selected_button = 0;
        }
        UiAction::Continue => {
            game_audio.play_select();
            if let Some(next_level) = level.next_level_index() {
                load_level_for_playing(next_level, level, texture, rl, thread, view_mode)?;
                *game_state = GameState::Playing;
            } else {
                *game_state = GameState::Victory;
            }
            *selected_button = 0;
        }
        UiAction::Quit => {
            game_audio.play_select();
            return Ok(true);
        }
    }

    Ok(false)
}

fn load_level_for_playing(
    index: usize,
    level: &mut LoadedLevel,
    texture: &mut Texture2D,
    rl: &mut RaylibHandle,
    thread: &RaylibThread,
    view_mode: &mut ViewMode,
) -> Result<(), String> {
    *level = load_level(index)?;
    *texture = create_framebuffer_texture(rl, thread, level)?;
    *view_mode = ViewMode::ThreeD;
    print_level_info(level);

    Ok(())
}

fn sync_cursor(rl: &mut RaylibHandle, game_state: GameState, gameplay_cursor: &mut bool) {
    let should_capture = game_state == GameState::Playing;

    if should_capture && !*gameplay_cursor {
        rl.disable_cursor();
        *gameplay_cursor = true;
    } else if !should_capture && *gameplay_cursor {
        rl.enable_cursor();
        *gameplay_cursor = false;
    }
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
