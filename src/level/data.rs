use bevy::{
    platform::collections::{HashMap, HashSet},
    prelude::*,
    tasks::IoTaskPool,
};

use std::{fs, path::Path, time::Duration};

use serde::{Deserialize, Serialize};

use crate::{
    error::ErrorSender,
    level::{DEFAULT_COLUMN_SPEED, editor::EditingLevelState},
    settings::LevelFolderPath,
};

pub struct LevelDataPlugin;

impl Plugin for LevelDataPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(save_level_data);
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

    pub fn load(path: &Path) -> Result<LevelData, LevelLoaderError> {
        let level_file_contents = fs::read(path)?;
        let deserialized_level_data = serde_json::from_slice(&level_file_contents)?;
        Ok(deserialized_level_data)
    }

    async fn save_inner(&self, path: &Path) -> Result<(), LevelLoaderError> {
        let serialized_level_data = serde_json::to_string_pretty(self)?;
        fs::write(path, serialized_level_data)?;
        Ok(())
    }
}

#[derive(Event)]
pub struct SaveLevelData;

fn save_level_data(
    _: On<SaveLevelData>,

    error_sender: Res<ErrorSender>,

    playing_level_state: Res<State<EditingLevelState>>,
    level_folder_path: Res<LevelFolderPath>,
    level_data: Res<LevelData>,
) {
    let Some(path_buf) = playing_level_state
        .as_deref()
        .clone()
        .map(|p| level_folder_path.to_path_buf().join(p))
    else {
        let _ = error_sender.send(Box::new("Not yet implemented a path selector"));

        return;
    };

    let error_sender_cloned = error_sender.clone();
    let level_data_cloned = level_data.clone();

    IoTaskPool::get()
        .spawn(async move {
            if let Err(error) = level_data_cloned.save_inner(&path_buf).await {
                let _ = error_sender_cloned.send(Box::new(error));
            }
        })
        .detach();
}
