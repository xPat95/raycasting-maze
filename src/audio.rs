use raylib::prelude::*;

const MUSIC_PATH: &str = "assets/audio/music/background.mp3";
const STEP_SOUND_PATH: &str = "assets/audio/sfx/steps.ogg";
const PORTAL_SOUND_PATH: &str = "assets/audio/sfx/portal.ogg";
const SELECT_SOUND_PATH: &str = "assets/audio/sfx/select.ogg";
const LEVELUP_SOUND_PATH: &str = "assets/audio/sfx/levelup.ogg";

const MUSIC_VOLUME: f32 = 0.35;
const STEP_VOLUME: f32 = 0.65;
const PORTAL_VOLUME: f32 = 0.6;
const SELECT_VOLUME: f32 = 0.75;
const LEVELUP_VOLUME: f32 = 0.75;
const STEP_INTERVAL: f32 = 0.32;
pub const PORTAL_SOUND_DISTANCE: f32 = 1.4;

pub struct GameAudio<'a> {
    music: Music<'a>,
    steps: Sound<'a>,
    portal: Sound<'a>,
    select: Sound<'a>,
    levelup: Sound<'a>,
    step_timer: f32,
}

impl<'a> GameAudio<'a> {
    pub fn load(audio: &'a RaylibAudio) -> Result<GameAudio<'a>, String> {
        let mut music = audio
            .new_music(MUSIC_PATH)
            .map_err(|error| format!("No se pudo cargar la musica de fondo: {error}"))?;
        music.set_looping(true);
        music.set_volume(MUSIC_VOLUME);
        music.play_stream();

        let steps = audio
            .new_sound(STEP_SOUND_PATH)
            .map_err(|error| format!("No se pudo cargar el sonido de pasos: {error}"))?;
        steps.set_volume(STEP_VOLUME);

        let portal = audio
            .new_sound(PORTAL_SOUND_PATH)
            .map_err(|error| format!("No se pudo cargar el sonido de portal: {error}"))?;
        portal.set_volume(PORTAL_VOLUME);

        let select = audio
            .new_sound(SELECT_SOUND_PATH)
            .map_err(|error| format!("No se pudo cargar el sonido de seleccion: {error}"))?;
        select.set_volume(SELECT_VOLUME);

        let levelup = audio
            .new_sound(LEVELUP_SOUND_PATH)
            .map_err(|error| format!("No se pudo cargar el sonido de level up: {error}"))?;
        levelup.set_volume(LEVELUP_VOLUME);

        Ok(GameAudio {
            music,
            steps,
            portal,
            select,
            levelup,
            step_timer: STEP_INTERVAL,
        })
    }

    pub fn update(&mut self, dt: f32) {
        self.music.update_stream();
        self.step_timer += dt;
    }

    pub fn play_steps_if_moved(&mut self, moved: bool) {
        if moved && self.step_timer >= STEP_INTERVAL {
            self.steps.play();
            self.step_timer = 0.0;
        }
    }

    pub fn update_portal_sound(&mut self, player_distance_to_exit: f32) {
        if player_distance_to_exit <= PORTAL_SOUND_DISTANCE {
            if !self.portal.is_playing() {
                self.portal.play();
            }
        } else if self.portal.is_playing() {
            self.portal.stop();
        }
    }

    pub fn stop_portal_sound(&self) {
        if self.portal.is_playing() {
            self.portal.stop();
        }
    }

    pub fn play_select(&self) {
        self.select.play();
    }

    pub fn play_levelup(&self) {
        self.levelup.play();
    }
}
