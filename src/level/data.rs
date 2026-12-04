use bevy::{
    platform::collections::{HashMap, HashSet},
    prelude::*,
    tasks::IoTaskPool,
};

use std::{
    fs,
    path::{Path, PathBuf},
    time::Duration,
};

use serde::{Deserialize, Serialize};

use crate::{
    error::{AsyncErrorAppExt, ErrorableTask},
    level::DEFAULT_COLUMN_SPEED,
};

pub struct LevelDataPlugin;

impl Plugin for LevelDataPlugin {
    fn build(&self, app: &mut App) {
        app.register_result_type::<(), LevelLoaderError>()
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

    async fn save_inner(&self) -> Result<(), LevelLoaderError> {
        let serialized_level_data = serde_json::to_string_pretty(self)?;
        fs::write(self.path.clone().unwrap(), serialized_level_data)?;
        Ok(())
    }
}

#[derive(Event, Clone)]
pub enum SaveLevelData {
    Save,
    SaveAs(PathBuf),
}

fn save_level_data(
    event: On<SaveLevelData>,
    mut commands: Commands,
    mut level_data: ResMut<LevelData>,
) {
    let event_cloned = event.clone();
    let level_data_cloned = level_data.clone();

    let task = match event_cloned {
        SaveLevelData::Save => todo!(),
        SaveLevelData::SaveAs(path_buf) => {
            level_data.path = Some(path_buf);

            IoTaskPool::get().spawn(async move { level_data_cloned.save_inner().await })
        }
    };

    commands.spawn(ErrorableTask(task));
}
