use bevy::{
    platform::collections::{HashMap, HashSet},
    prelude::*,
    tasks::AsyncComputeTaskPool,
};

use std::{
    fs,
    path::{Path, PathBuf},
    time::Duration,
};

use serde::{Deserialize, Serialize};

use crate::{error::ErrorChannel, level::DEFAULT_COLUMN_SPEED};

#[derive(Debug, thiserror::Error)]
#[error(transparent)]
pub enum LevelLoaderError {
    IoError(#[from] std::io::Error),
    JsonError(#[from] serde_json::Error),
}

#[derive(Resource, Deserialize, Serialize, Clone)]
pub struct LevelData {
    #[serde(skip)]
    pub path: Option<PathBuf>,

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
            path: None,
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

pub enum SaveLevelData {
    Save,
    SaveAs,
}

impl Command for SaveLevelData {
    type Out = ();

    fn apply(self, world: &mut World) -> Self::Out {
        let error_sender = world
            .get_resource::<ErrorChannel>()
            .expect("Resource ErrorChannel does not exist. this is a bug")
            .sender
            .clone();

        let level_data = world
            .get_resource::<LevelData>()
            .expect("Resource LevelData does not exist. this is a bug")
            .clone();

        AsyncComputeTaskPool::get()
            .spawn(async move {
                let path_buf = match (self, level_data.path.clone()) {
                    (SaveLevelData::Save, None) => todo!(),
                    (SaveLevelData::Save, Some(path_buf)) => path_buf,
                    // if a path is provided by the command then just use that one
                    // and overide the path in level_data itself
                    (SaveLevelData::SaveAs, _) => {
                        todo!()
                    }
                };

                if let Err(error) = level_data.save_inner(&path_buf).await {
                    error_sender.send(Box::new(error)).unwrap();
                }
            })
            .detach();
    }
}
