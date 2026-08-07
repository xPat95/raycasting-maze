mod framebuffer;
mod maze;

use framebuffer::Framebuffer;
use maze::Maze;
use maze::Tile;
use raylib::prelude::*;

const WINDOW_WIDTH: i32 = 760;
const WINDOW_HEIGHT: i32 = 440;
const PLAYER_SPEED: f32 = 4.0;
const ROTATION_SPEED: f32 = 2.5;

struct Player {
    x: f32,
    y: f32,
    angle: f32,
    fov: f32,
}

fn main() -> Result<(), String> {
    let maze = Maze::load_from_file("assets/laberinto.txt")?;
    let mut player = Player {
        x: maze.player_start.0 as f32 + 0.5,
        y: maze.player_start.1 as f32 + 0.5,
        angle: 0.0,
        fov: 60.0_f32.to_radians(),
    };
    let cell_size = (WINDOW_WIDTH as usize / maze.width).min(WINDOW_HEIGHT as usize / maze.height);
    let framebuffer_width = maze.width * cell_size;
    let framebuffer_height = maze.height * cell_size;
    let mut framebuffer = Framebuffer::new(framebuffer_width, framebuffer_height);

    let (mut rl, thread) = raylib::init()
        .size(WINDOW_WIDTH, WINDOW_HEIGHT)
        .title("Raycasting Maze - Vista 2D")
        .build();

    rl.set_target_fps(60);

    let image = Image::gen_image_color(
        framebuffer.width as i32,
        framebuffer.height as i32,
        Color::BLACK,
    );
    let mut texture = rl
        .load_texture_from_image(&thread, &image)
        .map_err(|error| format!("No se pudo crear la textura del framebuffer: {error}"))?;

    println!("Laberinto cargado: {}x{}", maze.width, maze.height);
    println!("Inicio del jugador: {:?}", maze.player_start);
    println!("Meta: {:?}", maze.goal);
    println!("Tipos de pared encontrados: {:?}", maze.wall_types());
    println!("Tamano de celda: {}x{} pixeles", cell_size, cell_size);
    println!("FOV preparado: {} grados", player.fov.to_degrees());

    while !rl.window_should_close() {
        let dt = rl.get_frame_time();
        update_player(&mut player, &maze, &rl, dt);
        render_maze(&maze, &player, &mut framebuffer, cell_size);
        texture
            .update_texture(framebuffer.pixels())
            .map_err(|error| format!("No se pudo actualizar el framebuffer: {error}"))?;

        let mut d = rl.begin_drawing(&thread);
        d.clear_background(Color::BLACK);
        d.draw_texture(&texture, 0, 0, Color::WHITE);
    }

    Ok(())
}

fn update_player(player: &mut Player, maze: &Maze, rl: &RaylibHandle, dt: f32) {
    if rl.is_key_down(KeyboardKey::KEY_A) {
        player.angle -= ROTATION_SPEED * dt;
    }

    if rl.is_key_down(KeyboardKey::KEY_D) {
        player.angle += ROTATION_SPEED * dt;
    }

    let mut movement = 0.0;

    if rl.is_key_down(KeyboardKey::KEY_W) {
        movement += PLAYER_SPEED * dt;
    }

    if rl.is_key_down(KeyboardKey::KEY_S) {
        movement -= PLAYER_SPEED * dt;
    }

    if movement != 0.0 {
        let new_x = player.x + player.angle.cos() * movement;
        let new_y = player.y + player.angle.sin() * movement;

        if maze.is_walkable(new_x.floor() as i32, new_y.floor() as i32) {
            player.x = new_x;
            player.y = new_y;
        }
    }
}

fn render_maze(maze: &Maze, player: &Player, framebuffer: &mut Framebuffer, cell_size: usize) {
    framebuffer.clear(Color::BLACK);

    for (y, row) in maze.tiles.iter().enumerate() {
        for (x, tile) in row.iter().enumerate() {
            let color = match tile {
                Tile::Empty => Color::new(35, 35, 35, 255),
                Tile::Wall('+') => Color::BLUE,
                Tile::Wall('-') => Color::RED,
                Tile::Wall('|') => Color::GREEN,
                Tile::Wall(_) => Color::WHITE,
                Tile::PlayerStart => Color::new(35, 35, 35, 255),
                Tile::Goal => Color::MAGENTA,
            };

            framebuffer.draw_rect(x * cell_size, y * cell_size, cell_size, cell_size, color);
        }
    }

    let player_x = (player.x * cell_size as f32) as i32;
    let player_y = (player.y * cell_size as f32) as i32;
    let player_size = (cell_size / 4).max(4);
    let half_player = player_size / 2;

    framebuffer.draw_rect(
        (player_x as usize).saturating_sub(half_player),
        (player_y as usize).saturating_sub(half_player),
        player_size,
        player_size,
        Color::YELLOW,
    );

    let line_length = cell_size as f32 * 0.45;
    let look_x = player_x + (player.angle.cos() * line_length) as i32;
    let look_y = player_y + (player.angle.sin() * line_length) as i32;
    framebuffer.draw_line(player_x, player_y, look_x, look_y, Color::WHITE);
}
