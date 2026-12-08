use bevy::{
    prelude::*,
    ui_widgets::{Activate, Button},
};

use crate::{
    error::ErrorSender,
    settings::LevelFolderPath,
    states::{AppState, MainMenuState},
};

pub struct LevelSelectorPluging;

impl Plugin for LevelSelectorPluging {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(MainMenuState::LevelSelector), setup_level_selector);
    }
}

fn setup_level_selector(
    mut commands: Commands,
    error_channel: Res<ErrorSender>,
    level_folder_path: Res<LevelFolderPath>,
) {
    let level_folder_contents = match level_folder_path.list_contents() {
        Ok(contents) => contents,
        Err(error) => {
            let _ = error_channel.send(Box::new(error));

            Vec::new()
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
        Children [
            @new_level_button()
            Node {
                width: px(200),
                height: percent(100),
            }
        ]
    }
}

fn level_selector_row(title: String, level_creator: String, music_artist: String) -> impl Scene {
    bsn! {
        Button
        Node {
            width: percent(100),
            height: px(64),
            border: px(2),
        }
        BackgroundColor(Color::BLACK)
        BorderColor::all(Color::WHITE)
        Children [
            Text(title)
            TextColor(Color::WHITE)
        ]
    }
}

fn new_level_button() -> impl Scene {
    fn open_editor(_: On<Activate>, mut next_app_state: ResMut<NextState<AppState>>) {
        next_app_state.set(AppState::Editor);
    }

    bsn! {
        Button
        Node {
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            border: px(2),
        }
        BackgroundColor(Color::BLACK)
        BorderColor::all(Color::WHITE)
        Children [
            Text("new level")
            TextColor(Color::WHITE)
        ]
        on(open_editor)
    }
}
