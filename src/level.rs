use crate::framebuffer::Framebuffer;
use crate::maze::Maze;
use crate::player::Player;
use crate::sprites::ExitType;
use crate::textures::{FloorTexture, WallTextures};

#[derive(Clone, Copy)]
pub struct LevelInfo {
    pub name: &'static str,
    pub map_path: &'static str,
    pub wall_texture_path: &'static str,
    pub floor_texture_path: &'static str,
    pub exit_type: ExitType,
}

pub const LEVELS: [LevelInfo; 5] = [
    LevelInfo {
        name: "Overworld",
        map_path: "assets/levels/overworld.txt",
        wall_texture_path: "assets/textures/walls/Overworld",
        floor_texture_path: "assets/textures/floors/overworld.png",
        exit_type: ExitType::OverworldCave,
    },
    LevelInfo {
        name: "Cave",
        map_path: "assets/levels/cave.txt",
        wall_texture_path: "assets/textures/walls/Cave",
        floor_texture_path: "assets/textures/floors/cave.png",
        exit_type: ExitType::DeepCave,
    },
    LevelInfo {
        name: "Ancient City",
        map_path: "assets/levels/ancient_city.txt",
        wall_texture_path: "assets/textures/walls/Ancient City",
        floor_texture_path: "assets/textures/floors/ancient_city.png",
        exit_type: ExitType::NetherPortal,
    },
    LevelInfo {
        name: "Nether",
        map_path: "assets/levels/nether.txt",
        wall_texture_path: "assets/textures/walls/Nether",
        floor_texture_path: "assets/textures/floors/nether.png",
        exit_type: ExitType::EndPortal,
    },
    LevelInfo {
        name: "End",
        map_path: "assets/levels/end.txt",
        wall_texture_path: "assets/textures/walls/End",
        floor_texture_path: "assets/textures/floors/end.png",
        exit_type: ExitType::FinalPortal,
    },
];

pub struct LoadedLevel {
    pub index: usize,
    pub info: LevelInfo,
    pub maze: Maze,
    pub player: Player,
    pub wall_textures: WallTextures,
    pub floor_texture: FloorTexture,
    pub framebuffer: Framebuffer,
    pub cell_size: usize,
}

impl LoadedLevel {
    pub fn reached_goal(&self) -> bool {
        let player_cell = (
            self.player.x.floor() as usize,
            self.player.y.floor() as usize,
        );

        player_cell == self.maze.goal
    }

    pub fn next_level_index(&self) -> Option<usize> {
        next_level_index(self.index)
    }
}

pub fn load_level(index: usize) -> Result<LoadedLevel, String> {
    let info = LEVELS
        .get(index)
        .ok_or_else(|| format!("Indice de nivel invalido: {index}"))?;
    let maze = Maze::load_from_file(info.map_path)?;
    let player = Player::new(
        maze.player_start.0 as f32 + 0.5,
        maze.player_start.1 as f32 + 0.5,
    );
    let wall_textures = WallTextures::load(info.wall_texture_path)?;
    let floor_texture = FloorTexture::load(info.floor_texture_path)?;
    let cell_size = (crate::WINDOW_WIDTH as usize / maze.width)
        .min(crate::WINDOW_HEIGHT as usize / maze.height);
    let framebuffer = Framebuffer::new(maze.width * cell_size, maze.height * cell_size);

    Ok(LoadedLevel {
        index,
        info: *info,
        maze,
        player,
        wall_textures,
        floor_texture,
        framebuffer,
        cell_size,
    })
}

pub fn next_level_index(index: usize) -> Option<usize> {
    if index + 1 < LEVELS.len() {
        Some(index + 1)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use super::{load_level, next_level_index, LEVELS};

    #[test]
    fn levels_have_explicit_order() {
        let names: Vec<&str> = LEVELS.iter().map(|level| level.name).collect();

        assert_eq!(
            names,
            vec!["Overworld", "Cave", "Ancient City", "Nether", "End"]
        );
    }

    #[test]
    fn loads_all_levels() {
        for index in 0..LEVELS.len() {
            let level = load_level(index).expect("level should load");

            assert!(level.maze.width > 0);
            assert!(level.maze.height > 0);
        }
    }

    #[test]
    fn returns_next_level_in_order() {
        assert_eq!(next_level_index(0), Some(1));
        assert_eq!(next_level_index(1), Some(2));
        assert_eq!(next_level_index(2), Some(3));
        assert_eq!(next_level_index(3), Some(4));
        assert_eq!(next_level_index(4), None);
    }
}
