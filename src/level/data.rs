use bevy::{
    platform::collections::{HashMap, HashSet},
    prelude::*,
    tasks::IoTaskPool,
};
use rfd::FileDialog;

use std::{
    fs,
    path::{Path, PathBuf},
    time::Duration,
};

use serde::{Deserialize, Serialize, de::Error};

use crate::{
    error::ErrorSender,
    level::{DEFAULT_COLUMN_SPEED, editor::EditingLevelState},
    settings::LevelFolderPath,
};

pub struct LevelDataPlugin;

impl Plugin for LevelDataPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(open_level_data)
            .add_observer(save_level_data)
            .add_systems(Startup, get_level_entries);
    }
}

#[derive(Debug, thiserror::Error)]
#[error(transparent)]
pub enum LevelLoaderError {
    IoError(#[from] std::io::Error),
    JsonError(#[from] serde_json::Error),
}

/// A component that represents a level in the level-data folder
#[derive(Component)]
pub struct LevelEntry {
    pub path: PathBuf,
    pub metadata: MetaData,
}

#[derive(Resource, Deserialize, Serialize, Clone)]
pub struct LevelData {
    pub metadata: MetaData,
    pub columns: [ColumnData; 6],
}

impl Default for LevelData {
    fn default() -> Self {
        Self::new("Untitled", "Unknown", "Unknown")
    }
}

#[derive(Deserialize, Serialize, Clone, PartialEq, Eq)]
pub struct MetaData {
    pub music_name: String,
    pub music_artist: String,
    pub level_creator: String,
}

impl MetaData {
    pub fn get(path: &Path) -> Result<Self, LevelLoaderError> {
        let contents = fs::read(path)?;
        let level_data_value: serde_json::Value = serde_json::from_slice(&contents)?;

        let metadata_value = level_data_value
            .pointer("/metadata")
            .ok_or(serde_json::Error::missing_field("metadata"))?;

        let metadata = serde_json::from_value(metadata_value.clone())?;

        Ok(metadata)
    }
}

#[derive(Deserialize, Serialize, Clone)]
pub struct ColumnData {
    pub speed: f32,
    pub tapping_notes: HashSet<Duration>,
    pub holding_notes: HashMap<Duration, Duration>,
}

impl Default for ColumnData {
    fn default() -> Self {
        Self {
            speed: DEFAULT_COLUMN_SPEED,
            tapping_notes: Default::default(),
            holding_notes: Default::default(),
        }
    }
}

impl LevelData {
    pub fn new(
        music_name: impl ToString,
        music_artist: impl ToString,
        level_creator: impl ToString,
    ) -> LevelData {
        Self {
            metadata: MetaData {
                music_name: music_name.to_string(),
                music_artist: music_artist.to_string(),
                level_creator: level_creator.to_string(),
            },
            columns: Default::default(),
        }
    }

    fn open(path: &Path) -> Result<LevelData, LevelLoaderError> {
        let level_file_contents = fs::read(path)?;
        let deserialized_level_data = serde_json::from_slice(&level_file_contents)?;
        Ok(deserialized_level_data)
    }

    fn save_inner(&self, path: &Path) -> Result<(), LevelLoaderError> {
        let serialized_level_data = serde_json::to_string_pretty(self)?;
        fs::write(path, serialized_level_data)?;
        Ok(())
    }

    fn spawn_save_inner(self, path_buf: PathBuf, error_sender: ErrorSender) {
        IoTaskPool::get()
            .spawn(async move {
                if let Err(error) = self.save_inner(&path_buf) {
                    let _ = error_sender.send(Box::new(error));
                }
            })
            .detach();
    }
}

#[derive(Event)]
pub enum SaveLevelData {
    Save,
    SaveAs,
}

fn save_level_data(
    event: On<SaveLevelData>,

    error_sender: Res<ErrorSender>,

    editing_level_state: Res<State<EditingLevelState>>,
    mut next_editing_level_state: ResMut<NextState<EditingLevelState>>,

    level_data: Res<LevelData>,
) {
    let path_buf = match (&*event, &***editing_level_state) {
        (SaveLevelData::Save, Some(path)) => path.to_path_buf(),
        _ => {
            let Some(path_buf) = FileDialog::new().save_file() else {
                return;
            };

            next_editing_level_state.set(EditingLevelState(Some(path_buf.clone())));

            path_buf
        }
    };

    level_data
        .clone()
        .spawn_save_inner(path_buf, error_sender.clone());
}

#[derive(Event)]
pub struct OpenLevelData;

fn open_level_data(
    _: On<OpenLevelData>,

    mut commands: Commands,

    error_sender: Res<ErrorSender>,

    mut next_editing_level_state: ResMut<NextState<EditingLevelState>>,
) {
    let Some(path_buf) = FileDialog::new().pick_file() else {
        return;
    };

    let level_data = match LevelData::open(&path_buf) {
        Ok(level_data) => level_data,
        Err(error) => {
            let _ = error_sender.send(Box::new(error));

            return;
        }
    };

    commands.insert_resource(level_data);

    next_editing_level_state.set(EditingLevelState(Some(path_buf)));
}

fn get_level_entries(
    mut commands: Commands,
    error_sender: Res<ErrorSender>,
    level_folder_path: Res<LevelFolderPath>,
) {
    let level_entries = match level_folder_path.list_contents() {
        Ok(level_entries) => level_entries,
        Err(error) => {
            let _ = error_sender.send(Box::new(error));

            return;
        }
    };

    level_entries.iter().for_each(|entry| {
        let level_path_buf = level_folder_path.to_path_buf().join(entry);
        commands.spawn(LevelEntry {
            metadata: match MetaData::get(&level_path_buf) {
                Ok(metadata) => metadata,
                Err(error) => {
                    let _ = error_sender.send(Box::new(error));

                    return;
                }
            },
            path: level_path_buf,
        });
    });
}
