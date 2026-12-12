use bevy::{
    feathers::{
        controls::{
            FeathersButton, FeathersDialog, FeathersDialogBody, FeathersDialogClose,
            FeathersDialogFooter, FeathersDialogHeader, FeathersTextInput,
            FeathersTextInputContainer,
        },
        display::caption,
    },
    platform::collections::{HashMap, HashSet},
    prelude::*,
    tasks::IoTaskPool,
    text::EditableText,
    ui_widgets::{Activate, RequestClose},
};

use std::{
    fs,
    path::{Path, PathBuf},
    time::Duration,
};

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

    fn spawn_save_inner(self, path_buf: PathBuf, error_sender: ErrorSender) {
        IoTaskPool::get()
            .spawn(async move {
                if let Err(error) = self.save_inner(&path_buf).await {
                    let _ = error_sender.send(Box::new(error));
                }
            })
            .detach();
    }
}

#[derive(Event)]
pub struct SaveLevelData;

fn save_level_data(
    _: On<SaveLevelData>,

    mut commands: Commands,

    error_sender: Res<ErrorSender>,

    editing_level_state: Res<State<EditingLevelState>>,
    level_folder_path: Res<LevelFolderPath>,
    level_data: Res<LevelData>,
) {
    let Some(path_buf) = editing_level_state
        .as_deref()
        .clone()
        .map(|s| level_folder_path.to_path_buf().join(s))
    else {
        // Spawn a save-as dialog if there isn't any
        commands.spawn_scene(save_as_dialog());

        return;
    };

    level_data
        .clone()
        .spawn_save_inner(path_buf, error_sender.clone());
}

#[derive(Component, Clone, Default)]
struct SaveAsTextInput;

fn save_as_dialog() -> impl Scene {
    fn on_save_button_press(
        _: On<Activate>,
        mut commands: Commands,

        mut next_editing_level_state: ResMut<NextState<EditingLevelState>>,
        save_as_editable_text: Single<&EditableText, With<SaveAsTextInput>>,
    ) {
        next_editing_level_state.set(EditingLevelState(Some(
            save_as_editable_text.value().to_string(),
        )));

        commands.trigger(SaveLevelData);
    }

    bsn! {
        @FeathersDialog {
            @width: percent(50),
            @contents: bsn_list! {
                @FeathersDialogHeader
                Children [
                    @caption("Save as")
                    --
                    @FeathersDialogClose
                ]
                --
                @FeathersDialogBody
                Children [
                    @FeathersTextInputContainer
                    Node {
                        flex_grow: 1.
                    }
                    Children [
                        @FeathersTextInput
                        SaveAsTextInput
                    ]
                ]
                --
                @FeathersDialogFooter
                Children [
                    @FeathersButton {
                        @caption: bsn! { @caption("Save")}
                    }
                    Node {
                        width: percent(100),
                        height: percent(100),
                    }
                    on(on_save_button_press)
                ]
            }
        }
        on(|event: On<RequestClose>, mut commands: Commands| {
            commands.entity(event.event_target()).despawn();
        })
    }
}
