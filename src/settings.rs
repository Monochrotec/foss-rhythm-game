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

#[derive(Debug, thiserror::Error)]
#[error("Failed to get entries in the levels folder. {0}")]
pub enum LevelFolderEntryErrors {
    IoError(#[from] std::io::Error),
    #[error("Failed to convert OsString to String.")]
    OsStringToStringError(std::ffi::OsString),
}

/// cannot define this with the thiserror derive macro
impl From<std::ffi::OsString> for LevelFolderEntryErrors {
    fn from(value: std::ffi::OsString) -> Self {
        Self::OsStringToStringError(value)
    }
}

#[derive(Resource, SettingsGroup, Reflect, Default)]
#[reflect(Resource, SettingsGroup, Default)]
pub enum LevelFolderPath {
    #[default]
    DataDir,
    Custom(PathBuf),
}

impl LevelFolderPath {
    pub fn to_path_buf(&self) -> PathBuf {
        match self {
            LevelFolderPath::DataDir => dirs::data_dir().unwrap().join(APP_NAME).join("levels"),
            LevelFolderPath::Custom(path_buf) => dirs::home_dir().unwrap().join(path_buf),
        }
    }

    pub fn list_contents(&self) -> Result<Vec<String>, LevelFolderEntryErrors> {
        let mut entries = Vec::new();

        for entry_result in self.to_path_buf().read_dir()? {
            entries.push(entry_result?.file_name().into_string()?);
        }

        Ok(entries)
    }
}
