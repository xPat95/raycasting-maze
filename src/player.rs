use crate::input::{GamepadInput, GAMEPAD_LOOK_SENSITIVITY};
use crate::maze::Maze;
use raylib::prelude::*;

const PLAYER_SPEED: f32 = 4.0;
const MOUSE_SENSITIVITY: f32 = 0.003;

pub struct Player {
    pub x: f32,
    pub y: f32,
    pub angle: f32,
    pub fov: f32,
}

impl Player {
    pub fn new(x: f32, y: f32) -> Player {
        Player {
            x,
            y,
            angle: 0.0,
            fov: 60.0_f32.to_radians(),
        }
    }
}

pub fn update_player(
    player: &mut Player,
    maze: &Maze,
    rl: &RaylibHandle,
    gamepad: &GamepadInput,
    dt: f32,
) -> bool {
    let mouse_delta = rl.get_mouse_delta();
    player.angle += mouse_delta.x * MOUSE_SENSITIVITY;
    player.angle += gamepad.look_x * GAMEPAD_LOOK_SENSITIVITY * dt;

    let mut forward_input = gamepad.move_forward;
    let mut side_input = gamepad.move_side;

    if rl.is_key_down(KeyboardKey::KEY_W) {
        forward_input += 1.0;
    }

    if rl.is_key_down(KeyboardKey::KEY_S) {
        forward_input -= 1.0;
    }

    if rl.is_key_down(KeyboardKey::KEY_A) {
        side_input -= 1.0;
    }

    if rl.is_key_down(KeyboardKey::KEY_D) {
        side_input += 1.0;
    }

    let input_magnitude = (forward_input * forward_input + side_input * side_input).sqrt();
    if input_magnitude > 1.0 {
        forward_input /= input_magnitude;
        side_input /= input_magnitude;
    }

    let forward_movement = forward_input * PLAYER_SPEED * dt;
    let side_movement = side_input * PLAYER_SPEED * dt;

    if forward_movement != 0.0 || side_movement != 0.0 {
        let new_x =
            player.x + player.angle.cos() * forward_movement - player.angle.sin() * side_movement;
        let new_y =
            player.y + player.angle.sin() * forward_movement + player.angle.cos() * side_movement;

        if maze.is_walkable(new_x.floor() as i32, new_y.floor() as i32) {
            let moved = new_x != player.x || new_y != player.y;
            player.x = new_x;
            player.y = new_y;
            return moved;
        }
    }

    false
}
