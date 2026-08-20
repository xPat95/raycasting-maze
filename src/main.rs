mod framebuffer;
mod maze;

use framebuffer::Framebuffer;
use maze::Maze;
use maze::Tile;
use raylib::prelude::*;

const WINDOW_WIDTH: i32 = 760;
const WINDOW_HEIGHT: i32 = 440;
const PLAYER_SPEED: f32 = 4.0;
const MOUSE_SENSITIVITY: f32 = 0.003;
const RAY_COUNT: usize = WINDOW_WIDTH as usize;
const RAY_STEP: f32 = 0.02;
const MINIMAP_CELL_SIZE: i32 = 8;
const MINIMAP_MARGIN: i32 = 10;
const WALL_HEIGHT_BLOCKS: f32 = 3.0;
const WALL_TEXTURE_PATH: &str = "assets/textures/walls/Overworld";

struct Player {
    x: f32,
    y: f32,
    angle: f32,
    fov: f32,
}

struct Intersect {
    distance: f32,
    wall: char,
    x: f32,
    y: f32,
    side: WallSide,
}

#[derive(Clone, Copy)]
enum WallSide {
    Vertical,
    Horizontal,
}

struct WallTextures {
    wall1: Image,
    wall2: Image,
    wall3: Image,
}

#[derive(Clone, Copy)]
enum ViewMode {
    TwoD,
    ThreeD,
}

fn main() -> Result<(), String> {
    let maze = Maze::load_from_file("assets/laberinto.txt")?;
    let mut player = Player {
        x: maze.player_start.0 as f32 + 0.5,
        y: maze.player_start.1 as f32 + 0.5,
        angle: 0.0,
        fov: 60.0_f32.to_radians(),
    };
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
            ViewMode::ThreeD => render_maze_3d(&maze, &player, &mut framebuffer, &wall_textures),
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

impl WallTextures {
    fn load(base_path: &str) -> Result<WallTextures, String> {
        Ok(WallTextures {
            wall1: Image::load_image(&format!("{base_path}/wall1.png"))
                .map_err(|error| format!("No se pudo cargar wall1.png: {error}"))?,
            wall2: Image::load_image(&format!("{base_path}/wall2.png"))
                .map_err(|error| format!("No se pudo cargar wall2.png: {error}"))?,
            wall3: Image::load_image(&format!("{base_path}/wall3.png"))
                .map_err(|error| format!("No se pudo cargar wall3.png: {error}"))?,
        })
    }

    fn get(&self, wall: char) -> &Image {
        match wall {
            '@' => &self.wall1,
            '#' => &self.wall2,
            '%' => &self.wall3,
            _ => &self.wall1,
        }
    }
}

fn update_player(player: &mut Player, maze: &Maze, rl: &RaylibHandle, dt: f32) {
    let mouse_delta = rl.get_mouse_delta();
    player.angle += mouse_delta.x * MOUSE_SENSITIVITY;

    let mut forward_movement = 0.0;
    let mut side_movement = 0.0;

    if rl.is_key_down(KeyboardKey::KEY_W) {
        forward_movement += PLAYER_SPEED * dt;
    }

    if rl.is_key_down(KeyboardKey::KEY_S) {
        forward_movement -= PLAYER_SPEED * dt;
    }

    if rl.is_key_down(KeyboardKey::KEY_A) {
        side_movement -= PLAYER_SPEED * dt;
    }

    if rl.is_key_down(KeyboardKey::KEY_D) {
        side_movement += PLAYER_SPEED * dt;
    }

    if forward_movement != 0.0 || side_movement != 0.0 {
        let new_x =
            player.x + player.angle.cos() * forward_movement - player.angle.sin() * side_movement;
        let new_y =
            player.y + player.angle.sin() * forward_movement + player.angle.cos() * side_movement;

        if maze.is_walkable(new_x.floor() as i32, new_y.floor() as i32) {
            player.x = new_x;
            player.y = new_y;
        }
    }
}

fn cast_ray(player_x: f32, player_y: f32, angle: f32, maze: &Maze) -> Option<Intersect> {
    let mut distance = 0.0;
    let max_distance = ((maze.width * maze.width + maze.height * maze.height) as f32).sqrt();
    let mut previous_cell_x = player_x.floor() as i32;
    let mut previous_cell_y = player_y.floor() as i32;
    let direction_x = angle.cos();
    let direction_y = angle.sin();

    while distance < max_distance {
        let x = player_x + distance * direction_x;
        let y = player_y + distance * direction_y;
        let cell_x = x.floor() as i32;
        let cell_y = y.floor() as i32;

        if cell_x < 0 || cell_y < 0 || cell_x >= maze.width as i32 || cell_y >= maze.height as i32 {
            return None;
        }

        if let Some(intersect) = wall_hit_in_step(
            player_x,
            player_y,
            direction_x,
            direction_y,
            previous_cell_x,
            previous_cell_y,
            cell_x,
            cell_y,
            maze,
        ) {
            return Some(intersect);
        }

        previous_cell_x = cell_x;
        previous_cell_y = cell_y;
        distance += RAY_STEP;
    }

    None
}

fn wall_hit_in_step(
    player_x: f32,
    player_y: f32,
    direction_x: f32,
    direction_y: f32,
    previous_cell_x: i32,
    previous_cell_y: i32,
    cell_x: i32,
    cell_y: i32,
    maze: &Maze,
) -> Option<Intersect> {
    let moved_x = cell_x != previous_cell_x;
    let moved_y = cell_y != previous_cell_y;

    if !moved_x && !moved_y {
        return None;
    }

    let vertical_distance = if moved_x && direction_x != 0.0 {
        let boundary_x = if cell_x > previous_cell_x {
            cell_x as f32
        } else {
            previous_cell_x as f32
        };

        Some((boundary_x - player_x) / direction_x)
    } else {
        None
    };

    let horizontal_distance = if moved_y && direction_y != 0.0 {
        let boundary_y = if cell_y > previous_cell_y {
            cell_y as f32
        } else {
            previous_cell_y as f32
        };

        Some((boundary_y - player_y) / direction_y)
    } else {
        None
    };

    let mut hits = Vec::new();

    match (vertical_distance, horizontal_distance) {
        (Some(vertical), Some(horizontal)) if vertical < horizontal => {
            hits.push((vertical, cell_x, previous_cell_y, WallSide::Vertical));
            hits.push((horizontal, cell_x, cell_y, WallSide::Horizontal));
        }
        (Some(vertical), Some(horizontal)) => {
            hits.push((horizontal, previous_cell_x, cell_y, WallSide::Horizontal));
            hits.push((vertical, cell_x, cell_y, WallSide::Vertical));
        }
        (Some(vertical), None) => {
            hits.push((vertical, cell_x, cell_y, WallSide::Vertical));
        }
        (None, Some(horizontal)) => {
            hits.push((horizontal, cell_x, cell_y, WallSide::Horizontal));
        }
        (None, None) => {}
    }

    for (distance, check_x, check_y, side) in hits {
        if check_x < 0
            || check_y < 0
            || check_x >= maze.width as i32
            || check_y >= maze.height as i32
        {
            return None;
        }

        if let Tile::Wall(wall) = maze.tiles[check_y as usize][check_x as usize] {
            let hit_x = player_x + direction_x * distance;
            let hit_y = player_y + direction_y * distance;

            return Some(Intersect {
                distance,
                wall,
                x: hit_x,
                y: hit_y,
                side,
            });
        }
    }

    None
}

fn wall_color(wall: char) -> Color {
    match wall {
        '@' => Color::BLUE,
        '#' => Color::new(55, 20, 90, 255),
        '%' => Color::WHITE,
        _ => Color::WHITE,
    }
}

fn render_maze_2d(maze: &Maze, player: &Player, framebuffer: &mut Framebuffer, cell_size: usize) {
    framebuffer.clear(Color::BLACK);

    for (y, row) in maze.tiles.iter().enumerate() {
        for (x, tile) in row.iter().enumerate() {
            let color = match tile {
                Tile::Empty => Color::new(35, 35, 35, 255),
                Tile::Wall(wall) => wall_color(*wall),
                Tile::PlayerStart => Color::new(35, 35, 35, 255),
                Tile::Goal => Color::MAGENTA,
            };

            framebuffer.draw_rect(x * cell_size, y * cell_size, cell_size, cell_size, color);
        }
    }

    let player_x = (player.x * cell_size as f32) as i32;
    let player_y = (player.y * cell_size as f32) as i32;

    for ray_index in 0..RAY_COUNT {
        let t = ray_index as f32 / (RAY_COUNT - 1) as f32;
        let ray_angle = player.angle - player.fov / 2.0 + player.fov * t;

        if let Some(intersect) = cast_ray(player.x, player.y, ray_angle, maze) {
            let hit_x = (intersect.x * cell_size as f32) as i32;
            let hit_y = (intersect.y * cell_size as f32) as i32;
            let base_color = match intersect.wall {
                '@' => Color::new(120, 170, 255, 255),
                '#' => Color::new(95, 45, 145, 255),
                '%' => Color::WHITE,
                _ => Color::WHITE,
            };
            let intensity = (1.0 - intersect.distance / 12.0).clamp(0.35, 1.0);
            let ray_color = Color::new(
                (base_color.r as f32 * intensity) as u8,
                (base_color.g as f32 * intensity) as u8,
                (base_color.b as f32 * intensity) as u8,
                255,
            );

            framebuffer.draw_line(player_x, player_y, hit_x, hit_y, ray_color);
        }
    }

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

fn render_maze_3d(
    maze: &Maze,
    player: &Player,
    framebuffer: &mut Framebuffer,
    wall_textures: &WallTextures,
) {
    let sky_color = Color::new(90, 150, 220, 255);
    let floor_color = Color::new(55, 55, 55, 255);
    let half_height = framebuffer.height / 2;

    framebuffer.draw_rect(0, 0, framebuffer.width, half_height, sky_color);
    framebuffer.draw_rect(
        0,
        half_height,
        framebuffer.width,
        framebuffer.height - half_height,
        floor_color,
    );

    let projection_plane_distance = (framebuffer.width as f32 / 2.0) / (player.fov / 2.0).tan();
    let column_width = framebuffer.width as f32 / RAY_COUNT as f32;

    for ray_index in 0..RAY_COUNT {
        let t = ray_index as f32 / (RAY_COUNT - 1) as f32;
        let ray_angle = player.angle - player.fov / 2.0 + player.fov * t;

        if let Some(intersect) = cast_ray(player.x, player.y, ray_angle, maze) {
            let corrected_distance =
                (intersect.distance * (ray_angle - player.angle).cos()).max(0.05);
            let wall_height = (projection_plane_distance * WALL_HEIGHT_BLOCKS / corrected_distance)
                .min(framebuffer.height as f32 * 2.0) as i32;
            let wall_top = framebuffer.height as i32 / 2 - wall_height / 2;
            let wall_bottom = framebuffer.height as i32 / 2 + wall_height / 2;
            let wall_start = wall_top.max(0);
            let wall_end = wall_bottom.min(framebuffer.height as i32);
            let column_x = (ray_index as f32 * column_width) as usize;
            let column_w = column_width.ceil() as usize;
            let wall_texture = wall_textures.get(intersect.wall);
            let texture_x = texture_x_from_intersect(&intersect, ray_angle, wall_texture);

            for screen_y in wall_start..wall_end {
                let texture_y =
                    texture_y_from_screen(screen_y, wall_top, wall_height, wall_texture);
                let color = wall_texture.get_color(texture_x, texture_y);

                for x in column_x..(column_x + column_w).min(framebuffer.width) {
                    framebuffer.draw_pixel(x, screen_y as usize, color);
                }
            }
        }
    }
}

fn texture_x_from_intersect(intersect: &Intersect, ray_angle: f32, texture: &Image) -> i32 {
    let mut texture_position = match intersect.side {
        WallSide::Vertical => intersect.y - intersect.y.floor(),
        WallSide::Horizontal => intersect.x - intersect.x.floor(),
    };

    if matches!(intersect.side, WallSide::Vertical) && ray_angle.cos() > 0.0
        || matches!(intersect.side, WallSide::Horizontal) && ray_angle.sin() < 0.0
    {
        texture_position = 1.0 - texture_position;
    }

    (texture_position.clamp(0.0, 0.999) * texture.width() as f32) as i32
}

fn texture_y_from_screen(screen_y: i32, wall_start: i32, wall_height: i32, texture: &Image) -> i32 {
    let wall_position = (screen_y - wall_start) as f32 / wall_height.max(1) as f32;
    let repeated_position = (wall_position * WALL_HEIGHT_BLOCKS).fract();

    (repeated_position.clamp(0.0, 0.999) * texture.height() as f32) as i32
}

#[cfg(test)]
mod tests {
    use super::{WallTextures, WALL_TEXTURE_PATH};

    #[test]
    fn loads_current_wall_textures() {
        let textures = WallTextures::load(WALL_TEXTURE_PATH).expect("wall textures should load");

        assert!(textures.wall1.width() > 0);
        assert!(textures.wall2.width() > 0);
        assert!(textures.wall3.width() > 0);
    }
}

fn draw_minimap(d: &mut RaylibDrawHandle, maze: &Maze, player: &Player) {
    let map_width = maze.width as i32 * MINIMAP_CELL_SIZE;
    let map_height = maze.height as i32 * MINIMAP_CELL_SIZE;
    let offset_x = WINDOW_WIDTH - map_width - MINIMAP_MARGIN;
    let offset_y = MINIMAP_MARGIN;

    d.draw_rectangle(
        offset_x - 2,
        offset_y - 2,
        map_width + 4,
        map_height + 4,
        Color::BLACK,
    );

    for (y, row) in maze.tiles.iter().enumerate() {
        for (x, tile) in row.iter().enumerate() {
            let color = match tile {
                Tile::Empty => Color::new(35, 35, 35, 255),
                Tile::Wall(wall) => wall_color(*wall),
                Tile::PlayerStart => Color::new(35, 35, 35, 255),
                Tile::Goal => Color::MAGENTA,
            };

            d.draw_rectangle(
                offset_x + x as i32 * MINIMAP_CELL_SIZE,
                offset_y + y as i32 * MINIMAP_CELL_SIZE,
                MINIMAP_CELL_SIZE,
                MINIMAP_CELL_SIZE,
                color,
            );
        }
    }

    let player_x = offset_x + (player.x * MINIMAP_CELL_SIZE as f32) as i32;
    let player_y = offset_y + (player.y * MINIMAP_CELL_SIZE as f32) as i32;
    let look_x = player_x + (player.angle.cos() * MINIMAP_CELL_SIZE as f32 * 1.5) as i32;
    let look_y = player_y + (player.angle.sin() * MINIMAP_CELL_SIZE as f32 * 1.5) as i32;

    d.draw_rectangle(player_x - 2, player_y - 2, 5, 5, Color::YELLOW);
    d.draw_line(player_x, player_y, look_x, look_y, Color::WHITE);
}
