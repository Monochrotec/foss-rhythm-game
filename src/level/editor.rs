use bevy::{
    feathers::{
        FeathersPlugins,
        controls::*,
        dark_theme::create_dark_theme,
        display::caption,
        rounded_corners::RoundedCorners,
        theme::{ThemeBackgroundColor, UiTheme},
        tokens,
    },
    prelude::*,
};

use crate::states::AppState;

pub struct LevelEditorPlugin;

impl Plugin for LevelEditorPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(FeathersPlugins)
            .insert_resource(UiTheme(create_dark_theme()))
            .add_systems(OnEnter(AppState::Editor), spawn_editor_ui);
    }
}

fn editor_ui() -> impl Scene {
    bsn! {
        Node {
            align_items: AlignItems::Start,
            justify_content: JustifyContent::End,
            padding: px(8),
            row_gap: px(8),
            width: percent(100),
            height: percent(100),
        }
        Children [
            @FeathersMenu
            Node {
                padding: px(8),
                width: percent(25),
                height: percent(100)
            }
            ThemeBackgroundColor(tokens::WINDOW_BG)
            Children [
                @FeathersMenuItem
                @button("do nothing button")
                Node {
                    width: percent(100)
                }
            ]
        ]
    }
}

fn button(text: &'static str) -> impl Scene {
    bsn! {
        @FeathersButton {
            @caption: bsn! { @caption(text) },
        }
    }
}

fn spawn_editor_ui(mut commands: Commands) {
    commands.spawn_scene(editor_ui());
}
