use crate::input::GamepadInput;
use crate::level::{LoadedLevel, LEVELS};
use crate::{WINDOW_HEIGHT, WINDOW_WIDTH};
use raylib::prelude::*;

pub const GAME_TITLE: &str = "Raycraft Maze";

#[derive(Clone, Copy)]
pub enum UiAction {
    None,
    Play,
    LevelSelect,
    Controls,
    StartLevel(usize),
    BackToMain,
    Continue,
    Quit,
}

pub fn draw_main_menu(
    d: &mut RaylibDrawHandle,
    selected_button: &mut usize,
    gamepad: &GamepadInput,
) -> UiAction {
    let mouse = d.get_mouse_position();
    let clicked = d.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_LEFT);
    let mut action = UiAction::None;
    update_selection(selected_button, 4, gamepad);

    draw_menu_background(d);
    draw_centered_text(d, GAME_TITLE, 72, 54, Color::new(220, 220, 220, 255));
    draw_centered_text(d, "Proyecto de Graficas", 138, 22, Color::YELLOW);

    if draw_button(d, "Jugar", 150, mouse, clicked, selected_button, 0, gamepad) {
        action = UiAction::Play;
    }
    if draw_button(
        d,
        "Seleccionar nivel",
        200,
        mouse,
        clicked,
        selected_button,
        1,
        gamepad,
    ) {
        action = UiAction::LevelSelect;
    }
    if draw_button(
        d,
        "Controles",
        250,
        mouse,
        clicked,
        selected_button,
        2,
        gamepad,
    ) {
        action = UiAction::Controls;
    }
    if draw_button(d, "Salir", 300, mouse, clicked, selected_button, 3, gamepad) {
        action = UiAction::Quit;
    }

    action
}

pub fn draw_level_select(
    d: &mut RaylibDrawHandle,
    selected_button: &mut usize,
    gamepad: &GamepadInput,
) -> UiAction {
    let mouse = d.get_mouse_position();
    let clicked = d.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_LEFT);
    let mut action = UiAction::None;
    update_selection(selected_button, LEVELS.len() + 1, gamepad);

    draw_menu_background(d);
    draw_centered_text(
        d,
        "Seleccionar nivel",
        58,
        38,
        Color::new(230, 230, 230, 255),
    );

    for (index, level) in LEVELS.iter().enumerate() {
        if draw_button(
            d,
            level.name,
            120 + index as i32 * 44,
            mouse,
            clicked,
            selected_button,
            index,
            gamepad,
        ) {
            action = UiAction::StartLevel(index);
        }
    }

    if draw_button(
        d,
        "Volver",
        352,
        mouse,
        clicked,
        selected_button,
        LEVELS.len(),
        gamepad,
    ) {
        action = UiAction::BackToMain;
    }

    action
}

pub fn draw_controls(
    d: &mut RaylibDrawHandle,
    selected_button: &mut usize,
    gamepad: &GamepadInput,
) -> UiAction {
    let mouse = d.get_mouse_position();
    let clicked = d.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_LEFT);
    update_selection(selected_button, 1, gamepad);

    draw_menu_background(d);
    draw_centered_text(d, "Controles", 58, 42, Color::new(230, 230, 230, 255));

    let panel = Rectangle::new(170.0, 96.0, 420.0, 230.0);
    d.draw_rectangle_rec(panel, Color::new(35, 35, 35, 230));
    d.draw_rectangle_lines_ex(panel, 3.0, Color::new(10, 10, 10, 255));

    let lines = [
        "TECLADO Y MOUSE",
        "W/S = avanzar / retroceder",
        "A/D = movimiento lateral",
        "Mouse = girar camara",
        "TAB = vista 2D / 3D",
        "",
        "MANDO",
        "Stick izquierdo = movimiento",
        "Stick derecho = girar camara",
        "Triangle = vista 2D / 3D",
        "Cross = aceptar    Circle = volver",
    ];

    for (index, line) in lines.iter().enumerate() {
        d.draw_text(line, 198, 116 + index as i32 * 20, 18, Color::RAYWHITE);
    }

    if draw_button(
        d,
        "Volver",
        352,
        mouse,
        clicked,
        selected_button,
        0,
        gamepad,
    ) {
        UiAction::BackToMain
    } else {
        UiAction::None
    }
}

pub fn draw_level_complete(
    d: &mut RaylibDrawHandle,
    level: &LoadedLevel,
    selected_button: &mut usize,
    gamepad: &GamepadInput,
) -> UiAction {
    let mouse = d.get_mouse_position();
    let clicked = d.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_LEFT);
    let mut action = UiAction::None;
    update_selection(selected_button, 2, gamepad);

    draw_menu_background(d);
    draw_centered_text(
        d,
        "Nivel completado",
        72,
        42,
        Color::new(235, 235, 235, 255),
    );
    draw_centered_text(d, level.info.name, 130, 28, Color::YELLOW);

    if draw_button(
        d,
        "Continuar",
        210,
        mouse,
        clicked,
        selected_button,
        0,
        gamepad,
    ) {
        action = UiAction::Continue;
    }
    if draw_button(
        d,
        "Menu principal",
        260,
        mouse,
        clicked,
        selected_button,
        1,
        gamepad,
    ) {
        action = UiAction::BackToMain;
    }

    action
}

pub fn draw_victory(
    d: &mut RaylibDrawHandle,
    selected_button: &mut usize,
    gamepad: &GamepadInput,
) -> UiAction {
    let mouse = d.get_mouse_position();
    let clicked = d.is_mouse_button_pressed(MouseButton::MOUSE_BUTTON_LEFT);
    let mut action = UiAction::None;
    update_selection(selected_button, 4, gamepad);

    draw_menu_background(d);
    draw_centered_text(
        d,
        "¡Juego completado!",
        58,
        44,
        Color::new(235, 235, 235, 255),
    );
    draw_centered_text(d, "Has completado los 5 niveles", 122, 24, Color::YELLOW);
    draw_centered_text(d, "El End ha quedado atrás", 154, 22, Color::RAYWHITE);

    if draw_button(
        d,
        "Jugar de nuevo",
        210,
        mouse,
        clicked,
        selected_button,
        0,
        gamepad,
    ) {
        action = UiAction::Play;
    }
    if draw_button(
        d,
        "Seleccionar nivel",
        260,
        mouse,
        clicked,
        selected_button,
        1,
        gamepad,
    ) {
        action = UiAction::LevelSelect;
    }
    if draw_button(
        d,
        "Menu principal",
        310,
        mouse,
        clicked,
        selected_button,
        2,
        gamepad,
    ) {
        action = UiAction::BackToMain;
    }
    if draw_button(d, "Salir", 360, mouse, clicked, selected_button, 3, gamepad) {
        action = UiAction::Quit;
    }

    action
}

fn draw_menu_background(d: &mut RaylibDrawHandle) {
    d.clear_background(Color::new(42, 29, 20, 255));

    for y in (0..WINDOW_HEIGHT).step_by(16) {
        for x in (0..WINDOW_WIDTH).step_by(16) {
            let shade = 22 + ((x / 16 + y / 16) % 4) * 8;
            d.draw_rectangle(x, y, 16, 16, Color::new(shade as u8, 24, 18, 255));
            if (x / 16 + y / 16) % 5 == 0 {
                d.draw_rectangle(x + 3, y + 4, 5, 4, Color::new(70, 48, 32, 255));
            }
        }
    }

    d.draw_rectangle(0, 0, WINDOW_WIDTH, WINDOW_HEIGHT, Color::new(0, 0, 0, 90));
}

fn draw_button(
    d: &mut RaylibDrawHandle,
    text: &str,
    y: i32,
    mouse: Vector2,
    clicked: bool,
    selected_button: &mut usize,
    button_index: usize,
    gamepad: &GamepadInput,
) -> bool {
    let width = 340;
    let height = 36;
    let x = WINDOW_WIDTH / 2 - width / 2;
    let rect = Rectangle::new(x as f32, y as f32, width as f32, height as f32);
    let hover = point_in_rect(mouse, rect);
    if hover {
        *selected_button = button_index;
    }

    let selected = *selected_button == button_index;
    let pressed = hover && d.is_mouse_button_down(MouseButton::MOUSE_BUTTON_LEFT);
    let fill = if pressed {
        Color::new(95, 95, 95, 255)
    } else if selected {
        Color::new(150, 150, 150, 255)
    } else if hover {
        Color::new(145, 145, 145, 255)
    } else {
        Color::new(115, 115, 115, 255)
    };
    let text_color = if hover || selected {
        Color::WHITE
    } else {
        Color::RAYWHITE
    };

    d.draw_rectangle_rec(rect, fill);
    d.draw_rectangle_lines_ex(rect, 3.0, Color::new(15, 15, 15, 255));
    d.draw_rectangle_lines(
        x + 3,
        y + 3,
        width - 6,
        height - 6,
        Color::new(170, 170, 170, 120),
    );

    let font_size = 20;
    let text_width = d.measure_text(text, font_size);
    d.draw_text(
        text,
        x + width / 2 - text_width / 2,
        y + height / 2 - font_size / 2,
        font_size,
        text_color,
    );

    (hover && clicked) || (selected && gamepad.accept_pressed)
}

fn draw_centered_text(d: &mut RaylibDrawHandle, text: &str, y: i32, font_size: i32, color: Color) {
    let width = d.measure_text(text, font_size);
    d.draw_text(text, WINDOW_WIDTH / 2 - width / 2, y, font_size, color);
}

fn point_in_rect(point: Vector2, rect: Rectangle) -> bool {
    point.x >= rect.x
        && point.x <= rect.x + rect.width
        && point.y >= rect.y
        && point.y <= rect.y + rect.height
}

fn update_selection(selected_button: &mut usize, button_count: usize, gamepad: &GamepadInput) {
    if button_count == 0 {
        *selected_button = 0;
        return;
    }

    if *selected_button >= button_count {
        *selected_button = button_count - 1;
    }

    if gamepad.menu_up_pressed {
        *selected_button = if *selected_button == 0 {
            button_count - 1
        } else {
            *selected_button - 1
        };
    }

    if gamepad.menu_down_pressed {
        *selected_button = (*selected_button + 1) % button_count;
    }
}
