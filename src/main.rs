mod error;
mod level;
mod settings;
mod states;

use bevy::{
    feathers::{FeathersPlugins, dark_theme::create_dark_theme, palette, theme::UiTheme},
    prelude::*,
    settings::SettingsPlugin,
};

use crate::{
    error::MyErrorHandlerPlugin,
    level::MyLevelPlugin,
    states::{MainMenuState, MyStatePlugin},
};

const APP_NAME: &str = "org.Monochrotec.foss-rhythm-game";
const WINDOW_HEIGHT: f32 = 1080.;

fn main() {
    App::new()
        .add_plugins((
            DefaultPlugins.set(ImagePlugin::default_nearest()),
            FeathersPlugins,
            SettingsPlugin::new(APP_NAME),
            MyErrorHandlerPlugin,
            MyStatePlugin,
            MyLevelPlugin,
        ))
        .insert_resource(UiTheme(create_dark_theme()))
        .insert_resource(ClearColor(palette::GRAY_0))
        .add_systems(Startup, (setup_camera, straight_to_level_selector))
        .run();
}

fn straight_to_level_selector(mut next_main_menu_state: ResMut<NextState<MainMenuState>>) {
    next_main_menu_state.set(MainMenuState::LevelSelector);
}

fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}
