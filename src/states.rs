use std::path::PathBuf;

use bevy::prelude::*;

pub struct MyStatePlugin;

impl Plugin for MyStatePlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<AppState>().add_sub_state::<EditingLevel>();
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
pub struct EditingLevel(pub PathBuf);
