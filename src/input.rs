use raylib::prelude::*;

pub const GAMEPAD_ID: i32 = 0;
pub const GAMEPAD_DEADZONE: f32 = 0.15;
pub const GAMEPAD_LOOK_SENSITIVITY: f32 = 2.4;

pub const GAMEPAD_CROSS: GamepadButton = GamepadButton::GAMEPAD_BUTTON_RIGHT_FACE_DOWN;
pub const GAMEPAD_CIRCLE: GamepadButton = GamepadButton::GAMEPAD_BUTTON_RIGHT_FACE_RIGHT;
pub const GAMEPAD_TRIANGLE: GamepadButton = GamepadButton::GAMEPAD_BUTTON_RIGHT_FACE_UP;

pub struct GamepadInput {
    pub connected: bool,
    pub move_forward: f32,
    pub move_side: f32,
    pub look_x: f32,
    pub accept_pressed: bool,
    pub cancel_pressed: bool,
    pub toggle_view_pressed: bool,
    pub menu_up_pressed: bool,
    pub menu_down_pressed: bool,
    stick_navigation_ready: bool,
}

impl GamepadInput {
    pub fn new() -> GamepadInput {
        GamepadInput {
            connected: false,
            move_forward: 0.0,
            move_side: 0.0,
            look_x: 0.0,
            accept_pressed: false,
            cancel_pressed: false,
            toggle_view_pressed: false,
            menu_up_pressed: false,
            menu_down_pressed: false,
            stick_navigation_ready: true,
        }
    }

    pub fn update(&mut self, rl: &RaylibHandle) {
        self.connected = rl.is_gamepad_available(GAMEPAD_ID);
        self.move_forward = 0.0;
        self.move_side = 0.0;
        self.look_x = 0.0;
        self.accept_pressed = false;
        self.cancel_pressed = false;
        self.toggle_view_pressed = false;
        self.menu_up_pressed = false;
        self.menu_down_pressed = false;

        if !self.connected {
            self.stick_navigation_ready = true;
            return;
        }

        let left_x = apply_deadzone(
            rl.get_gamepad_axis_movement(GAMEPAD_ID, GamepadAxis::GAMEPAD_AXIS_LEFT_X),
        );
        let left_y = apply_deadzone(
            rl.get_gamepad_axis_movement(GAMEPAD_ID, GamepadAxis::GAMEPAD_AXIS_LEFT_Y),
        );
        let right_x = apply_deadzone(
            rl.get_gamepad_axis_movement(GAMEPAD_ID, GamepadAxis::GAMEPAD_AXIS_RIGHT_X),
        );

        self.move_side = left_x;
        self.move_forward = -left_y;
        self.normalize_movement();
        self.look_x = right_x;

        self.accept_pressed = rl.is_gamepad_button_pressed(GAMEPAD_ID, GAMEPAD_CROSS);
        self.cancel_pressed = rl.is_gamepad_button_pressed(GAMEPAD_ID, GAMEPAD_CIRCLE);
        self.toggle_view_pressed = rl.is_gamepad_button_pressed(GAMEPAD_ID, GAMEPAD_TRIANGLE);

        let dpad_up =
            rl.is_gamepad_button_pressed(GAMEPAD_ID, GamepadButton::GAMEPAD_BUTTON_LEFT_FACE_UP);
        let dpad_down =
            rl.is_gamepad_button_pressed(GAMEPAD_ID, GamepadButton::GAMEPAD_BUTTON_LEFT_FACE_DOWN);
        let stick_y = apply_deadzone(
            rl.get_gamepad_axis_movement(GAMEPAD_ID, GamepadAxis::GAMEPAD_AXIS_LEFT_Y),
        );

        if dpad_up {
            self.menu_up_pressed = true;
        }
        if dpad_down {
            self.menu_down_pressed = true;
        }

        if stick_y.abs() < 0.35 {
            self.stick_navigation_ready = true;
        } else if self.stick_navigation_ready {
            self.menu_up_pressed = stick_y < -0.35;
            self.menu_down_pressed = stick_y > 0.35;
            self.stick_navigation_ready = false;
        }
    }

    fn normalize_movement(&mut self) {
        let magnitude =
            (self.move_forward * self.move_forward + self.move_side * self.move_side).sqrt();

        if magnitude > 1.0 {
            self.move_forward /= magnitude;
            self.move_side /= magnitude;
        }
    }
}

fn apply_deadzone(value: f32) -> f32 {
    if value.abs() < GAMEPAD_DEADZONE {
        0.0
    } else {
        let sign = value.signum();
        let normalized = (value.abs() - GAMEPAD_DEADZONE) / (1.0 - GAMEPAD_DEADZONE);

        sign * normalized.clamp(0.0, 1.0)
    }
}
