use std::fmt::Display;

use bevy::{
    prelude::*,
    ui_widgets::{Activate, Button},
};

use crate::{
    level::data::LevelEntry,
    states::{AppState, MainMenuState},
};

pub struct LevelSelectorPluging;

impl Plugin for LevelSelectorPluging {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(MainMenuState::LevelSelector), setup_level_selector);
    }
}

fn setup_level_selector(mut commands: Commands, level_entry_query: Query<&LevelEntry>) {
    let mut level_selector_row_entities: Vec<Entity> = level_entry_query
        .iter()
        .map(|level_entry| {
            commands
                .spawn_scene(level_selector_row(
                    level_entry.metadata.music_name.clone(),
                    level_entry.metadata.music_artist.clone(),
                    level_entry.metadata.level_creator.clone(),
                ))
                .id()
        })
        .collect();

    level_selector_row_entities.push(commands.spawn_scene(new_level_button()).id());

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
        DespawnOnExit::<MainMenuState>(MainMenuState::LevelSelector)
        LevelSelectorContainer
        Node {
            flex_direction: FlexDirection::Column,
        }
    }
}

fn level_selector_row(
    music_name: impl Display,
    music_artist: impl Display,
    level_creator: impl Display,
) -> impl Scene {
    let text = format!("{music_name} // Music by {music_artist} // Level by {level_creator}");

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
            Text(text)
            TextColor(Color::WHITE)
        ]
    }
}

fn new_level_button() -> impl Scene {
    fn open_editor(_: On<Activate>, mut next_app_state: ResMut<NextState<AppState>>) {
        next_app_state.set(AppState::Editor);
    }

    bsn! {
        @level_selector_row("New level", "", "")
        on(open_editor)
    }
}
