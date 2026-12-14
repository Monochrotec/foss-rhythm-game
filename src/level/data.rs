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

use serde::{Deserialize, Serialize};

use crate::{
    error::ErrorSender,
    level::{DEFAULT_COLUMN_SPEED, editor::EditingLevelState},
};

pub struct LevelDataPlugin;

impl Plugin for LevelDataPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(open_level_data)
            .add_observer(save_level_data);
    }
}

#[derive(Debug, thiserror::Error)]
#[error(transparent)]
pub enum LevelLoaderError {
    IoError(#[from] std::io::Error),
    JsonError(#[from] serde_json::Error),
}

#[derive(Resource, Deserialize, Serialize, Clone)]
pub struct LevelData {
    pub name: String,
    pub columns: [ColumnData; 6],
}

impl Default for LevelData {
    fn default() -> Self {
        Self::new("Untitled".to_string())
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
    pub fn new(name: String) -> LevelData {
        Self {
            name,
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
