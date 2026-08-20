use crate::caster::{Intersect, WallSide};
use raylib::prelude::*;

pub const WALL_HEIGHT_BLOCKS: f32 = 3.0;
pub const WALL_TEXTURE_PATH: &str = "assets/textures/walls/Overworld";
pub const FLOOR_TEXTURE_PATH: &str = "assets/textures/floors/overworld.png";

pub struct WallTextures {
    wall1: Image,
    wall2: Image,
    wall3: Image,
}

pub struct FloorTexture {
    image: Image,
}

impl WallTextures {
    pub fn load(base_path: &str) -> Result<WallTextures, String> {
        Ok(WallTextures {
            wall1: Image::load_image(&format!("{base_path}/wall1.png"))
                .map_err(|error| format!("No se pudo cargar wall1.png: {error}"))?,
            wall2: Image::load_image(&format!("{base_path}/wall2.png"))
                .map_err(|error| format!("No se pudo cargar wall2.png: {error}"))?,
            wall3: Image::load_image(&format!("{base_path}/wall3.png"))
                .map_err(|error| format!("No se pudo cargar wall3.png: {error}"))?,
        })
    }

    pub fn get(&self, wall: char) -> &Image {
        match wall {
            '@' => &self.wall1,
            '#' => &self.wall2,
            '%' => &self.wall3,
            _ => &self.wall1,
        }
    }
}

impl FloorTexture {
    pub fn load(path: &str) -> Result<FloorTexture, String> {
        Ok(FloorTexture {
            image: Image::load_image(path)
                .map_err(|error| format!("No se pudo cargar la textura de suelo: {error}"))?,
        })
    }

    pub fn image(&self) -> &Image {
        &self.image
    }
}

pub fn texture_x_from_intersect(intersect: &Intersect, ray_angle: f32, texture: &Image) -> i32 {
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

pub fn texture_y_from_screen(
    screen_y: i32,
    wall_start: i32,
    wall_height: i32,
    texture: &Image,
) -> i32 {
    let wall_position = (screen_y - wall_start) as f32 / wall_height.max(1) as f32;
    let repeated_position = (wall_position * WALL_HEIGHT_BLOCKS).fract();

    (repeated_position.clamp(0.0, 0.999) * texture.height() as f32) as i32
}

#[cfg(test)]
mod tests {
    use super::{FloorTexture, WallTextures, FLOOR_TEXTURE_PATH, WALL_TEXTURE_PATH};

    #[test]
    fn loads_current_wall_textures() {
        let textures = WallTextures::load(WALL_TEXTURE_PATH).expect("wall textures should load");

        assert!(textures.wall1.width() > 0);
        assert!(textures.wall2.width() > 0);
        assert!(textures.wall3.width() > 0);
    }

    #[test]
    fn loads_current_floor_texture() {
        let texture = FloorTexture::load(FLOOR_TEXTURE_PATH).expect("floor texture should load");

        assert!(texture.image.width() > 0);
        assert!(texture.image.height() > 0);
    }
}
