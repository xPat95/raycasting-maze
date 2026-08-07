mod framebuffer;
mod maze;

use framebuffer::Framebuffer;
use maze::Maze;
use maze::Tile;
use raylib::prelude::*;

const WINDOW_WIDTH: i32 = 760;
const WINDOW_HEIGHT: i32 = 440;

fn main() -> Result<(), String> {
    let maze = Maze::load_from_file("assets/laberinto.txt")?;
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

    while !rl.window_should_close() {
        render_maze(&maze, &mut framebuffer, cell_size);
        texture
            .update_texture(framebuffer.pixels())
            .map_err(|error| format!("No se pudo actualizar el framebuffer: {error}"))?;

        let mut d = rl.begin_drawing(&thread);
        d.clear_background(Color::BLACK);
        d.draw_texture(&texture, 0, 0, Color::WHITE);
    }

    Ok(())
}

fn render_maze(maze: &Maze, framebuffer: &mut Framebuffer, cell_size: usize) {
    framebuffer.clear(Color::BLACK);

    for (y, row) in maze.tiles.iter().enumerate() {
        for (x, tile) in row.iter().enumerate() {
            let color = match tile {
                Tile::Empty => Color::new(35, 35, 35, 255),
                Tile::Wall('+') => Color::BLUE,
                Tile::Wall('-') => Color::RED,
                Tile::Wall('|') => Color::GREEN,
                Tile::Wall(_) => Color::WHITE,
                Tile::PlayerStart => Color::YELLOW,
                Tile::Goal => Color::MAGENTA,
            };

            framebuffer.draw_rect(x * cell_size, y * cell_size, cell_size, cell_size, color);
        }
    }
}
