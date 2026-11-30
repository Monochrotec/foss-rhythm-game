use bevy::{
    feathers::{
        FeathersPlugins,
        constants::fonts,
        containers,
        controls::*,
        dark_theme::create_dark_theme,
        display,
        font_styles::InheritableFont,
        theme::{ThemeBackgroundColor, UiTheme},
        tokens,
    },
    prelude::*,
    ui_widgets::ValueChange,
};

const PADDING: Val = Val::Px(4.);
const SPACING: Val = Val::Px(4.);

use crate::states::AppState;

pub struct LevelEditorPlugin;

impl Plugin for LevelEditorPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(FeathersPlugins)
            .add_sub_state::<EditorState>()
            .insert_resource(UiTheme(create_dark_theme()))
            .add_systems(OnEnter(AppState::Editor), spawn_editor_ui);
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, SubStates)]
#[source(AppState = AppState::Editor)]
enum EditorState {
    #[default]
    LevelSettings,
    NoteEditor,
}

fn editor_ui() -> impl Scene {
    bsn! {
        Node {
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Start,
            flex_direction: FlexDirection::Column,
            column_gap: SPACING,
            width: percent(100),
            height: percent(100),
        }
        Children [
            @top_bar()
            --
            @level_settings()
        ]
    }
}

fn top_bar() -> impl Scene {
    fn update_editor_state_from_selection(
        event: On<ValueChange<Entity>>,
        mut next_editor_state: ResMut<NextState<EditorState>>,
        options_query: Query<&OptionIndex>,
    ) {
        if let Ok(option) = options_query.get(event.value) {
            next_editor_state.set(
                // the numbers are the index of the possible selections
                match option.0 {
                    0 => EditorState::LevelSettings,
                    1 => EditorState::NoteEditor,
                    _ => panic!("Unimplemented editor state"),
                },
            );
        }
    }

    bsn! {
        Node {
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Start,
            padding: PADDING,
            column_gap: SPACING,
            width: percent(100),
            height: px(32),
        }
        ThemeBackgroundColor(tokens::WINDOW_BG)
        Children [
            @containers::flex_spacer()
            --
            @FeathersSelect {
                @options: list_rows_from_strings(["Level settings", "Note editor"], Some(0)),
            }
            Node {
                height: percent(100),
                width: percent(20),
            }
            on(update_editor_state_from_selection)
        ]
    }
}

fn level_settings() -> impl Scene {
    bsn! {
        DespawnOnExit::<EditorState>(EditorState::LevelSettings)
        Node {
            flex_grow: 1.,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::End,
            padding: PADDING,
            column_gap: SPACING,
            width: percent(100),
        }
        Children [
            Node {
                align_items: AlignItems::Start,
                justify_content: JustifyContent::Start,
                flex_direction: FlexDirection::Column,
                padding: PADDING,
                column_gap: SPACING,
                width: percent(25),
                height: percent(100),
            }
            ThemeBackgroundColor(tokens::WINDOW_BG)
            Children [
                @column_speed_settings(0)
                --
                @column_speed_settings(1)
                --
                @column_speed_settings(2)
                --
                @column_speed_settings(3)
                --
                @column_speed_settings(4)
                --
                @column_speed_settings(5)
                --
            ]
        ]
    }
}

fn column_speed_settings(column_id: u8) -> impl Scene {
    let text = format!("Column {column_id} speed");

    bsn! {
        Node {
            align_items: AlignItems::Start,
            justify_content: JustifyContent::Start,
            column_gap: SPACING,
            width: percent(100),
            height: px(32),
        }
        InheritableFont {
            font: fonts::REGULAR,
        }
        Children [
            @display::caption(text)
            --
            @containers::flex_spacer()
            --
            @FeathersNumberInput
        ]
    }
}

fn spawn_editor_ui(mut commands: Commands) {
    commands.spawn_scene(editor_ui());
}
