use crate::maze::{Maze, Tile};

pub const RAY_STEP: f32 = 0.02;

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
