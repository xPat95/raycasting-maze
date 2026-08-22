#[derive(Clone, Copy, PartialEq)]
pub enum GameState {
    MainMenu,
    LevelSelect,
    Controls,
    Playing,
    LevelComplete,
    GameComplete,
}
