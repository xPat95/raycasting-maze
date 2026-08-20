use crate::maze::{Maze, Tile};

const DDA_EPSILON: f32 = 0.000001;

pub struct Intersect {
    pub distance: f32,
    pub wall: char,
    pub x: f32,
    pub y: f32,
    pub side: WallSide,
}

#[derive(Clone, Copy)]
pub enum WallSide {
    Vertical,
    Horizontal,
}

pub fn cast_ray(player_x: f32, player_y: f32, angle: f32, maze: &Maze) -> Option<Intersect> {
    let direction_x = angle.cos();
    let direction_y = angle.sin();
    let mut cell_x = player_x.floor() as i32;
    let mut cell_y = player_y.floor() as i32;

    if cell_x < 0 || cell_y < 0 || cell_x >= maze.width as i32 || cell_y >= maze.height as i32 {
        return None;
    }

    let delta_dist_x = if direction_x.abs() < DDA_EPSILON {
        f32::INFINITY
    } else {
        (1.0 / direction_x).abs()
    };
    let delta_dist_y = if direction_y.abs() < DDA_EPSILON {
        f32::INFINITY
    } else {
        (1.0 / direction_y).abs()
    };

    let (step_x, mut side_dist_x) = if direction_x < 0.0 {
        (-1, (player_x - cell_x as f32) * delta_dist_x)
    } else {
        (1, (cell_x as f32 + 1.0 - player_x) * delta_dist_x)
    };
    let (step_y, mut side_dist_y) = if direction_y < 0.0 {
        (-1, (player_y - cell_y as f32) * delta_dist_y)
    } else {
        (1, (cell_y as f32 + 1.0 - player_y) * delta_dist_y)
    };

    loop {
        let (distance, side) = if side_dist_x <= side_dist_y + DDA_EPSILON {
            let distance = side_dist_x;
            side_dist_x += delta_dist_x;
            cell_x += step_x;
            (distance, WallSide::Vertical)
        } else {
            let distance = side_dist_y;
            side_dist_y += delta_dist_y;
            cell_y += step_y;
            (distance, WallSide::Horizontal)
        };

        if cell_x < 0 || cell_y < 0 || cell_x >= maze.width as i32 || cell_y >= maze.height as i32 {
            return None;
        }

        if let Tile::Wall(wall) = maze.tiles[cell_y as usize][cell_x as usize] {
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
}
