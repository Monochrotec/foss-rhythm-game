use std::path::PathBuf;

use bevy::prelude::*;

pub struct MyStatePlugin;

impl Plugin for MyStatePlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<AppState>()
            .add_sub_state::<EditingLevelState>()
            .add_sub_state::<PlayingLevelState>();
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, States)]
pub enum AppState {
    #[default]
    MainMenu,
    InGame,
    Editor,
}

#[derive(Clone, PartialEq, Eq, Hash, Debug, Default, SubStates)]
#[source(AppState = AppState::Editor)]
pub enum EditingLevelState {
    #[default]
    New,
    AlreadyExisting(PathBuf),
}

#[derive(Clone, PartialEq, Eq, Hash, Debug, Default, SubStates)]
#[source(AppState = AppState::InGame)]
pub struct PlayingLevelState(pub PathBuf);
