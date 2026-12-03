mod level;
mod settings;
mod states;

use bevy::{feathers::palette, prelude::*};

use crate::{
    level::MyLevelPlugin,
    settings::MySettingsPlugin,
    states::{AppState, MyStatePlugin},
};

const APP_NAME: &str = "org.Monochrotec.foss-rhythm-game";
const WINDOW_HEIGHT: f32 = 1080.;

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins.set(ImagePlugin::default_nearest()),
            MyStatePlugin,
            MyLevelPlugin,
            MySettingsPlugin,
        ))
        .insert_resource(ClearColor(palette::GRAY_0))
        .add_systems(Startup, (setup_camera, straight_to_editor))
        .run();
}

fn straight_to_editor(mut next_app_state: ResMut<NextState<AppState>>) {
    next_app_state.set(AppState::Editor);
}

fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}
