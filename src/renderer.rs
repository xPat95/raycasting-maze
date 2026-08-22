use crate::caster::cast_ray;
use crate::framebuffer::Framebuffer;
use crate::level::LevelVisuals;
use crate::maze::{Maze, Tile};
use crate::player::Player;
use crate::sprites::{render_exit_sprite, ExitSprites, ExitType};
use crate::textures::{
    texture_x_from_intersect, texture_y_from_screen, FloorTexture, WallTextures, WALL_HEIGHT_BLOCKS,
};
use raylib::prelude::*;

pub const RAY_COUNT: usize = crate::WINDOW_WIDTH as usize;
const CAMERA_HEIGHT: f32 = 1.5;

pub fn wall_color(wall: char) -> Color {
    match wall {
        '@' => Color::BLUE,
        '#' => Color::new(55, 20, 90, 255),
        '%' => Color::WHITE,
        _ => Color::WHITE,
    }
}

pub fn render_maze_2d(
    maze: &Maze,
    player: &Player,
    framebuffer: &mut Framebuffer,
    cell_size: usize,
) {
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
        let ray_angle = ray_angle_for_column(ray_index, RAY_COUNT, player.angle, player.fov);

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

pub fn render_maze_3d(
    maze: &Maze,
    player: &Player,
    framebuffer: &mut Framebuffer,
    wall_textures: &WallTextures,
    floor_texture: &FloorTexture,
    exit_sprites: &ExitSprites,
    exit_type: ExitType,
    visuals: LevelVisuals,
) {
    let half_height = framebuffer.height / 2;
    let mut depth_buffer = vec![f32::INFINITY; framebuffer.width];

    framebuffer.draw_rect(0, 0, framebuffer.width, half_height, visuals.sky_color);

    render_floor(framebuffer, player, floor_texture, visuals);

    let projection_plane_distance = (framebuffer.width as f32 / 2.0) / (player.fov / 2.0).tan();
    let column_width = framebuffer.width as f32 / RAY_COUNT as f32;

    for ray_index in 0..RAY_COUNT {
        let ray_angle = ray_angle_for_column(ray_index, RAY_COUNT, player.angle, player.fov);

        if let Some(intersect) = cast_ray(player.x, player.y, ray_angle, maze) {
            let corrected_distance =
                (intersect.distance * (ray_angle - player.angle).cos()).max(0.05);
            let projected_wall_height =
                projection_plane_distance * WALL_HEIGHT_BLOCKS / corrected_distance;
            let screen_center = framebuffer.height as f32 / 2.0;
            let wall_top = screen_center - projected_wall_height / 2.0;
            let wall_bottom = screen_center + projected_wall_height / 2.0;
            let visible_start = wall_top.max(0.0).ceil() as i32;
            let visible_end = wall_bottom.min(framebuffer.height as f32).ceil() as i32;
            let column_x = (ray_index as f32 * column_width) as usize;
            let column_w = column_width.ceil() as usize;
            let wall_texture = wall_textures.get(intersect.wall);
            let texture_x = texture_x_from_intersect(&intersect, ray_angle, wall_texture);

            for x in column_x..(column_x + column_w).min(framebuffer.width) {
                depth_buffer[x] = corrected_distance;
            }

            for screen_y in visible_start..visible_end {
                let texture_y =
                    texture_y_from_screen(screen_y, wall_top, projected_wall_height, wall_texture);
                let color = apply_ambient(wall_texture.get_color(texture_x, texture_y), visuals);

                for x in column_x..(column_x + column_w).min(framebuffer.width) {
                    framebuffer.draw_pixel(x, screen_y as usize, color);
                }
            }
        }
    }

    render_exit_sprite(
        framebuffer,
        player,
        exit_sprites,
        exit_type,
        maze.goal,
        &depth_buffer,
    );
}

fn render_floor(
    framebuffer: &mut Framebuffer,
    player: &Player,
    floor_texture: &FloorTexture,
    visuals: LevelVisuals,
) {
    let texture = floor_texture.image();
    let horizon = framebuffer.height as i32 / 2;
    let projection_plane_distance = (framebuffer.width as f32 / 2.0) / (player.fov / 2.0).tan();

    for screen_y in horizon..framebuffer.height as i32 {
        let screen_distance_from_horizon = (screen_y - horizon).max(1) as f32;
        let row_distance = CAMERA_HEIGHT * projection_plane_distance / screen_distance_from_horizon;

        for screen_x in 0..framebuffer.width {
            let ray_angle =
                ray_angle_for_column(screen_x, framebuffer.width, player.angle, player.fov);
            let corrected_distance = row_distance / (ray_angle - player.angle).cos();
            let world_x = player.x + ray_angle.cos() * corrected_distance;
            let world_y = player.y + ray_angle.sin() * corrected_distance;
            let texture_x =
                ((world_x - world_x.floor()).clamp(0.0, 0.999) * texture.width() as f32) as i32;
            let texture_y =
                ((world_y - world_y.floor()).clamp(0.0, 0.999) * texture.height() as f32) as i32;
            let color = apply_ambient(texture.get_color(texture_x, texture_y), visuals);

            framebuffer.draw_pixel(screen_x, screen_y as usize, color);
        }
    }
}

fn apply_ambient(color: Color, visuals: LevelVisuals) -> Color {
    let tint_r = visuals.light_tint.r as f32 / 255.0;
    let tint_g = visuals.light_tint.g as f32 / 255.0;
    let tint_b = visuals.light_tint.b as f32 / 255.0;

    Color::new(
        (color.r as f32 * visuals.ambient_light * tint_r).clamp(0.0, 255.0) as u8,
        (color.g as f32 * visuals.ambient_light * tint_g).clamp(0.0, 255.0) as u8,
        (color.b as f32 * visuals.ambient_light * tint_b).clamp(0.0, 255.0) as u8,
        color.a,
    )
}

fn ray_angle_for_column(column: usize, column_count: usize, player_angle: f32, fov: f32) -> f32 {
    let camera_x = 2.0 * column as f32 / (column_count - 1) as f32 - 1.0;
    let angle_offset = (camera_x * (fov / 2.0).tan()).atan();

    player_angle + angle_offset
}
