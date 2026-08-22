use crate::framebuffer::Framebuffer;
use crate::player::Player;
use raylib::prelude::*;

const SOURCE_PATH: &str = "assets/sprites/source_textures";
const SPRITE_FRAME_TIME: f32 = 0.12;
const END_FRAME_COUNT: usize = 8;

#[derive(Clone, Copy)]
pub enum ExitType {
    OverworldCave,
    DeepCave,
    NetherPortal,
    EndPortal,
    FinalPortal,
}

pub struct ExitSprites {
    overworld_cave: ExitSprite,
    deep_cave: ExitSprite,
    nether_portal: ExitSprite,
    end_portal: ExitSprite,
    final_portal: ExitSprite,
    animation_time: f32,
    pub nether_portal_frames: usize,
}

struct ExitSprite {
    frames: Vec<SpriteFrame>,
    width_blocks: f32,
    height_blocks: f32,
}

struct SpriteFrame {
    width: usize,
    height: usize,
    pixels: Vec<Color>,
}

struct SourceTextures {
    black: Image,
    stone: Image,
    deepslate: Image,
    obsidian: Image,
    nether_portal: Image,
    end_portal: Image,
    end_portal_frame_top: Image,
    end_portal_frame_side: Image,
    end_portal_frame_eye: Image,
    bedrock: Image,
}

impl ExitSprites {
    pub fn load() -> Result<ExitSprites, String> {
        let source = SourceTextures::load()?;
        let nether_portal_frames = detect_vertical_frames(&source.nether_portal);

        Ok(ExitSprites {
            overworld_cave: build_cave_exit(&source.stone, &source.black, false),
            deep_cave: build_cave_exit(&source.deepslate, &source.black, true),
            nether_portal: build_nether_portal(&source.obsidian, &source.nether_portal),
            end_portal: build_end_portal(&source),
            final_portal: build_final_portal(&source),
            animation_time: 0.0,
            nether_portal_frames,
        })
    }

    pub fn update(&mut self, dt: f32) {
        self.animation_time += dt;
    }

    pub fn nether_portal_frame_count(&self) -> usize {
        self.nether_portal_frames
    }

    fn get(&self, exit_type: ExitType) -> &ExitSprite {
        match exit_type {
            ExitType::OverworldCave => &self.overworld_cave,
            ExitType::DeepCave => &self.deep_cave,
            ExitType::NetherPortal => &self.nether_portal,
            ExitType::EndPortal => &self.end_portal,
            ExitType::FinalPortal => &self.final_portal,
        }
    }
}

impl SourceTextures {
    fn load() -> Result<SourceTextures, String> {
        Ok(SourceTextures {
            black: load_source("black.png")?,
            stone: load_source("stone.png")?,
            deepslate: load_source("deepslate.png")?,
            obsidian: load_source("obsidian.png")?,
            nether_portal: load_source("nether_portal.png")?,
            end_portal: load_source("end_portal.png")?,
            end_portal_frame_top: load_source("end_portal_frame_top.png")?,
            end_portal_frame_side: load_source("end_portal_frame_side.png")?,
            end_portal_frame_eye: load_source("end_portal_frame_eye.png")?,
            bedrock: load_source("bedrock.png")?,
        })
    }
}

impl SpriteFrame {
    fn new(width: usize, height: usize) -> SpriteFrame {
        SpriteFrame {
            width,
            height,
            pixels: vec![Color::BLANK; width * height],
        }
    }

    fn set_pixel(&mut self, x: usize, y: usize, color: Color) {
        if x < self.width && y < self.height {
            self.pixels[y * self.width + x] = color;
        }
    }

    fn get_pixel(&self, x: usize, y: usize) -> Color {
        self.pixels[y * self.width + x]
    }
}

pub fn render_exit_sprite(
    framebuffer: &mut Framebuffer,
    player: &Player,
    exit_sprites: &ExitSprites,
    exit_type: ExitType,
    goal: (usize, usize),
    depth_buffer: &[f32],
) {
    let sprite = exit_sprites.get(exit_type);
    let frame_index =
        ((exit_sprites.animation_time / SPRITE_FRAME_TIME) as usize) % sprite.frames.len();
    let frame = &sprite.frames[frame_index];
    let sprite_x = goal.0 as f32 + 0.5;
    let sprite_y = goal.1 as f32 + 0.5;
    let dx = sprite_x - player.x;
    let dy = sprite_y - player.y;
    let forward_x = player.angle.cos();
    let forward_y = player.angle.sin();
    let right_x = -player.angle.sin();
    let right_y = player.angle.cos();
    let camera_depth = dx * forward_x + dy * forward_y;

    if camera_depth <= 0.05 {
        return;
    }

    let side_distance = dx * right_x + dy * right_y;
    let camera_x = side_distance / (camera_depth * (player.fov / 2.0).tan());

    if camera_x.abs() > 1.35 {
        return;
    }

    let projection_plane_distance = (framebuffer.width as f32 / 2.0) / (player.fov / 2.0).tan();
    let screen_center_x = ((camera_x + 1.0) * 0.5 * framebuffer.width as f32) as i32;
    let projected_height = (projection_plane_distance * sprite.height_blocks / camera_depth) as i32;
    let projected_width = (projection_plane_distance * sprite.width_blocks / camera_depth) as i32;

    if projected_width <= 0 || projected_height <= 0 {
        return;
    }

    let top = framebuffer.height as i32 / 2 - projected_height / 2;
    let left = screen_center_x - projected_width / 2;

    for screen_x in left.max(0)..(left + projected_width).min(framebuffer.width as i32) {
        if let Some(wall_depth) = depth_buffer.get(screen_x as usize) {
            if camera_depth >= *wall_depth {
                continue;
            }
        }

        let texture_x =
            ((screen_x - left) as f32 / projected_width as f32 * frame.width as f32) as usize;

        for screen_y in top.max(0)..(top + projected_height).min(framebuffer.height as i32) {
            let texture_y =
                ((screen_y - top) as f32 / projected_height as f32 * frame.height as f32) as usize;
            let color = frame.get_pixel(
                texture_x.min(frame.width - 1),
                texture_y.min(frame.height - 1),
            );

            if color.a == 0 {
                continue;
            }

            if color.a == 255 {
                framebuffer.draw_pixel(screen_x as usize, screen_y as usize, color);
            } else {
                framebuffer.blend_pixel(screen_x as usize, screen_y as usize, color);
            }
        }
    }
}

fn load_source(file_name: &str) -> Result<Image, String> {
    let path = format!("{SOURCE_PATH}/{file_name}");

    Image::load_image(&path).map_err(|error| format!("No se pudo cargar {path}: {error}"))
}

fn detect_vertical_frames(image: &Image) -> usize {
    if image.width() > 0 && image.height() % image.width() == 0 {
        (image.height() / image.width()) as usize
    } else {
        1
    }
}

fn build_cave_exit(border: &Image, black: &Image, deep: bool) -> ExitSprite {
    let width = 64;
    let height = if deep { 88 } else { 80 };
    let mut frame = SpriteFrame::new(width, height);

    for y in 0..height {
        for x in 0..width {
            let nx = (x as f32 / (width - 1) as f32) * 2.0 - 1.0;
            let ny = (y as f32 / (height - 1) as f32) * 2.0 - 1.0;
            let wobble = if deep {
                ((x / 7 + y / 9) % 3) as f32 * 0.035
            } else {
                ((x / 8 + y / 11) % 3) as f32 * 0.025
            };
            let outer = (nx / 0.82).powi(2) + ((ny + 0.1) / 1.05).powi(2);
            let inner_width = if deep { 0.42 } else { 0.46 };
            let inner_height = if deep { 0.76 } else { 0.72 };
            let inner = (nx / inner_width).powi(2) + ((ny + 0.03) / inner_height).powi(2);

            if outer <= 1.0 + wobble {
                if inner <= 1.0 {
                    let mut color = tiled_color(black, x, y);
                    color.r = (color.r as f32 * if deep { 0.55 } else { 0.7 }) as u8;
                    color.g = (color.g as f32 * if deep { 0.55 } else { 0.7 }) as u8;
                    color.b = (color.b as f32 * if deep { 0.6 } else { 0.75 }) as u8;
                    frame.set_pixel(x, y, color);
                } else {
                    frame.set_pixel(x, y, tiled_color(border, x, y));
                }
            }
        }
    }

    ExitSprite {
        frames: vec![frame],
        width_blocks: if deep { 1.8 } else { 1.7 },
        height_blocks: if deep { 2.45 } else { 2.25 },
    }
}

fn build_nether_portal(obsidian: &Image, nether_portal: &Image) -> ExitSprite {
    let width = 64;
    let height = 96;
    let frame_count = detect_vertical_frames(nether_portal);
    let frame_size = nether_portal.width() as usize;
    let mut frames = Vec::with_capacity(frame_count);

    for frame_index in 0..frame_count {
        let mut frame = SpriteFrame::new(width, height);

        for y in 0..height {
            for x in 0..width {
                let border = x < 12 || x >= width - 12 || y < 10 || y >= height - 10;
                let color = if border {
                    tiled_color(obsidian, x, y)
                } else {
                    let tx = ((x - 12) * frame_size / (width - 24)) as i32;
                    let ty = ((y - 10) * frame_size / (height - 20)) as i32
                        + (frame_index * frame_size) as i32;
                    nether_portal.get_color(tx, ty)
                };

                frame.set_pixel(x, y, color);
            }
        }

        frames.push(frame);
    }

    ExitSprite {
        frames,
        width_blocks: 2.0,
        height_blocks: 3.0,
    }
}

fn build_end_portal(source: &SourceTextures) -> ExitSprite {
    let width = 80;
    let height = 80;
    let mut frames = Vec::with_capacity(END_FRAME_COUNT);

    for frame_index in 0..END_FRAME_COUNT {
        let mut frame = SpriteFrame::new(width, height);

        for y in 0..height {
            for x in 0..width {
                let border = x < 16 || x >= width - 16 || y < 16 || y >= height - 16;

                if border {
                    let image = if y < 16 || y >= height - 16 {
                        if (x / 16 + frame_index) % 3 == 0 {
                            &source.end_portal_frame_eye
                        } else {
                            &source.end_portal_frame_top
                        }
                    } else {
                        &source.end_portal_frame_side
                    };
                    frame.set_pixel(x, y, tiled_color(image, x, y));
                } else {
                    frame.set_pixel(
                        x,
                        y,
                        animated_end_color(&source.end_portal, x, y, frame_index),
                    );
                }
            }
        }

        frames.push(frame);
    }

    ExitSprite {
        frames,
        width_blocks: 2.1,
        height_blocks: 2.25,
    }
}

fn build_final_portal(source: &SourceTextures) -> ExitSprite {
    let width = 96;
    let height = 96;
    let mut frames = Vec::with_capacity(END_FRAME_COUNT);

    for frame_index in 0..END_FRAME_COUNT {
        let mut frame = SpriteFrame::new(width, height);

        for y in 0..height {
            for x in 0..width {
                let main_frame = x < 18 || x >= width - 18 || y < 18 || y >= height - 18;
                let extension = (x >= 38 && x < 58 && y < 12)
                    || (x >= 38 && x < 58 && y >= height - 12)
                    || (y >= 38 && y < 58 && x < 12)
                    || (y >= 38 && y < 58 && x >= width - 12);

                if main_frame || extension {
                    frame.set_pixel(x, y, tiled_color(&source.bedrock, x, y));
                } else {
                    frame.set_pixel(
                        x,
                        y,
                        animated_end_color(&source.end_portal, x + 19, y + 11, frame_index),
                    );
                }
            }
        }

        frames.push(frame);
    }

    ExitSprite {
        frames,
        width_blocks: 2.35,
        height_blocks: 2.7,
    }
}

fn animated_end_color(image: &Image, x: usize, y: usize, frame_index: usize) -> Color {
    let tx = ((x * 3 + frame_index * 5) % image.width() as usize) as i32;
    let ty = ((y * 3 + frame_index * 7) % image.height() as usize) as i32;

    image.get_color(tx, ty)
}

fn tiled_color(image: &Image, x: usize, y: usize) -> Color {
    image.get_color(
        (x % image.width() as usize) as i32,
        (y % image.height() as usize) as i32,
    )
}
