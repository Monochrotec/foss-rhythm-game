use bevy::{
    feathers::{
        FeathersPlugins, containers,
        controls::*,
        dark_theme::create_dark_theme,
        display::caption,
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
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Start,
            padding: px(4),
            column_gap: px(4),
            width: percent(100),
            height: px(32)
        }
        ThemeBackgroundColor(tokens::WINDOW_BG)
        Children [
            @containers::flex_spacer()
            --
            @FeathersSelect {
                @options: list_rows_from_strings(["Level settings", "Node editor", "Pippis"], Some(0)),
            }
            Node {
                height: percent(100),
                width: percent(20),
            }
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
