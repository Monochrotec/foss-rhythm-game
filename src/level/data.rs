use bevy::{
    platform::collections::{HashMap, HashSet},
    prelude::*,
    tasks::IoTaskPool,
};

use std::{fs, path::Path, time::Duration};

use serde::{Deserialize, Serialize};

use crate::level::DEFAULT_NOTE_MOVEMENT_SPEED;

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
            speed: DEFAULT_NOTE_MOVEMENT_SPEED,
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

    pub fn save(&self, path: &Path) {
        let self_cloned = self.clone();
        let path_buf = path.to_path_buf();

        // run this as a seperate task to not block
        // any other code
        IoTaskPool::get()
            .spawn(async move {
                match self_cloned.save_inner(&path_buf).await {
                    Ok(_) => info!("Saved level '{}'.", self_cloned.name),
                    Err(error) => error!(
                        "Failed to save level '{}' to '{}'. {error}",
                        self_cloned.name,
                        path_buf.display(),
                    ),
                }
            })
            .detach();
    }

    async fn save_inner(&self, path: &Path) -> Result<(), LevelLoaderError> {
        let serialized_level_data = serde_json::to_string_pretty(self)?;
        fs::write(path, serialized_level_data)?;
        Ok(())
    }
}
