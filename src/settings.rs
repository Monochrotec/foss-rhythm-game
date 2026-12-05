use std::path::PathBuf;

use bevy::{
    platform::collections::HashMap,
    prelude::*,
    settings::{ReflectSettingsGroup, SettingsGroup},
};

use crate::APP_NAME;

#[derive(Debug, Reflect, Clone, Copy, PartialEq, Eq, Hash)]
pub enum KeybindAction {
    Pause,
    PressNote(u8),
}

#[derive(Resource, SettingsGroup, Reflect, Deref, DerefMut)]
#[reflect(Resource, SettingsGroup, Default)]
pub struct Keybinds(HashMap<KeyCode, KeybindAction>);

impl Default for Keybinds {
    fn default() -> Self {
        let binds = HashMap::from([
            (KeyCode::Escape, KeybindAction::Pause),
            (KeyCode::KeyA, KeybindAction::PressNote(0)),
            (KeyCode::KeyS, KeybindAction::PressNote(1)),
            (KeyCode::KeyD, KeybindAction::PressNote(2)),
            (KeyCode::KeyJ, KeybindAction::PressNote(3)),
            (KeyCode::KeyK, KeybindAction::PressNote(4)),
            (KeyCode::KeyL, KeybindAction::PressNote(5)),
        ]);

        Self(binds)
    }
}

impl Keybinds {
    pub fn is_keybind_pressed(&self, action: &KeybindAction, input: &ButtonInput<KeyCode>) -> bool {
        for keycode in input.get_pressed() {
            if self.get(keycode) == Some(action) {
                return true;
            }
        }

        false
    }

    pub fn is_keybind_just_pressed(
        &self,
        action: &KeybindAction,
        input: &ButtonInput<KeyCode>,
    ) -> bool {
        for keycode in input.get_just_pressed() {
            if self.get(keycode) == Some(action) {
                return true;
            }
        }

        false
    }
}

#[derive(Resource, SettingsGroup, Reflect, Default)]
pub enum LevelFolderPath {
    #[default]
    DataDir,
    Custom(PathBuf),
}

impl LevelFolderPath {
    pub fn to_path_buf(&self) -> Option<PathBuf> {
        match self {
            LevelFolderPath::DataDir => dirs::data_dir().map(|p| p.join(APP_NAME).join("levels")),
            LevelFolderPath::Custom(path_buf) => dirs::home_dir().map(|p| p.join(path_buf)),
        }
    }
}
