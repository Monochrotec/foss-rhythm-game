use bevy::{prelude::*, ui_widgets::Button};

use crate::{error::ErrorChannel, settings::LevelFolderPath, states::MainMenuState};

pub struct LevelSelectorPluging;

impl Plugin for LevelSelectorPluging {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(MainMenuState::LevelSelector), setup_level_selector);
    }
}

fn setup_level_selector(
    mut commands: Commands,
    error_channel: Res<ErrorChannel>,
    level_folder_path: Res<LevelFolderPath>,
) {
    let level_folder_contents = match level_folder_path.list_contents() {
        Ok(contents) => contents,
        Err(error) => {
            let _ = error_channel.sender.send(Box::new(error));

            return;
        }
    };

    let level_selector_row_entities: Vec<Entity> = level_folder_contents
        .into_iter()
        .map(|entry| {
            commands
                .spawn_scene(level_selector_row(
                    entry,
                    "unknown".into(),
                    "unknown".into(),
                ))
                .id()
        })
        .collect();

    commands
        .spawn_scene(bsn! {
            @level_selector_container()
            Node {
                width: percent(100),
            }
        })
        .add_children(&level_selector_row_entities);
}

#[derive(Component, Clone, Default)]
struct LevelSelectorContainer;

fn level_selector_container() -> impl Scene {
    bsn! {
        LevelSelectorContainer
        Node {
            flex_direction: FlexDirection::Column,
        }
    }
}

fn level_selector_row(title: String, level_creator: String, music_artist: String) -> impl Scene {
    bsn! {
        Button
        Node {
            width: percent(100),
            height: px(64),
        }
        BackgroundColor(Color::BLACK)
        Children [
            Text::new(title)
        ]
    }
}
