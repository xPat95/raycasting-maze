use crate::maze::{Maze, Tile};
use crate::player::Player;
use crate::renderer::wall_color;
use raylib::prelude::*;

const MINIMAP_CELL_SIZE: i32 = 8;
const MINIMAP_MARGIN: i32 = 10;

pub fn draw_minimap(d: &mut RaylibDrawHandle, maze: &Maze, player: &Player) {
    let map_width = maze.width as i32 * MINIMAP_CELL_SIZE;
    let map_height = maze.height as i32 * MINIMAP_CELL_SIZE;
    let offset_x = crate::WINDOW_WIDTH - map_width - MINIMAP_MARGIN;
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
