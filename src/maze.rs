use std::collections::BTreeSet;
use std::fs;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tile {
    Empty,
    Wall(char),
    PlayerStart,
    Goal,
}

#[derive(Debug)]
pub struct Maze {
    pub tiles: Vec<Vec<Tile>>,
    pub width: usize,
    pub height: usize,
    pub player_start: (usize, usize),
    pub goal: (usize, usize),
}

impl Maze {
    pub fn load_from_file(path: &str) -> Result<Maze, String> {
        let contents = fs::read_to_string(path)
            .map_err(|error| format!("No se pudo leer el laberinto: {error}"))?;

        Maze::from_text(&contents)
    }

    pub fn from_text(text: &str) -> Result<Maze, String> {
        let rows: Vec<&str> = text.lines().collect();

        if rows.is_empty() {
            return Err("El archivo del laberinto esta vacio".to_string());
        }

        let height = rows.len();
        let width = rows[0].chars().count();
        let mut tiles = Vec::with_capacity(height);
        let mut player_start = None;
        let mut goal = None;

        for (y, row) in rows.iter().enumerate() {
            if row.chars().count() != width {
                return Err("El laberinto debe ser rectangular".to_string());
            }

            let mut tile_row = Vec::with_capacity(width);

            for (x, character) in row.chars().enumerate() {
                let tile = match character {
                    ' ' => Tile::Empty,
                    '+' | '-' | '|' | '~' | '/' => Tile::Wall(character),
                    'p' => {
                        if player_start.replace((x, y)).is_some() {
                            return Err("El laberinto tiene mas de un inicio p".to_string());
                        }
                        Tile::PlayerStart
                    }
                    'g' => {
                        if goal.replace((x, y)).is_some() {
                            return Err("El laberinto tiene mas de una meta g".to_string());
                        }
                        Tile::Goal
                    }
                    other => {
                        return Err(format!("Caracter no reconocido en el laberinto: {other}"));
                    }
                };

                tile_row.push(tile);
            }

            tiles.push(tile_row);
        }

        Ok(Maze {
            tiles,
            width,
            height,
            player_start: player_start.ok_or("El laberinto no tiene inicio p")?,
            goal: goal.ok_or("El laberinto no tiene meta g")?,
        })
    }

    pub fn wall_types(&self) -> Vec<char> {
        let mut wall_types = BTreeSet::new();

        for row in &self.tiles {
            for tile in row {
                if let Tile::Wall(character) = tile {
                    wall_types.insert(*character);
                }
            }
        }

        wall_types.into_iter().collect()
    }

    pub fn is_walkable(&self, x: i32, y: i32) -> bool {
        if x < 0 || y < 0 || x >= self.width as i32 || y >= self.height as i32 {
            return false;
        }

        !matches!(self.tiles[y as usize][x as usize], Tile::Wall(_))
    }
}

#[cfg(test)]
mod tests {
    use super::{Maze, Tile};

    #[test]
    fn loads_custom_maze() {
        let text = include_str!("../assets/laberinto.txt");
        let maze = Maze::from_text(text).expect("maze should load");

        assert_eq!(maze.width, 19);
        assert_eq!(maze.height, 11);
        assert_eq!(maze.player_start, (1, 1));
        assert_eq!(maze.goal, (14, 3));
        assert_eq!(maze.wall_types(), vec!['+', '-', '/', '|', '~']);
        assert_eq!(maze.tiles[1][1], Tile::PlayerStart);
        assert_eq!(maze.tiles[3][14], Tile::Goal);
    }

    #[test]
    fn detects_walkable_cells() {
        let text = include_str!("../assets/laberinto.txt");
        let maze = Maze::from_text(text).expect("maze should load");

        assert!(maze.is_walkable(1, 1));
        assert!(maze.is_walkable(14, 3));
        assert!(!maze.is_walkable(0, 0));
        assert!(!maze.is_walkable(-1, 1));
        assert!(!maze.is_walkable(maze.width as i32, 1));
    }
}
