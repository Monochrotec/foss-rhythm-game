use bevy::{
    feathers::{
        FeathersPlugins,
        constants::fonts,
        containers::*,
        controls::*,
        dark_theme::create_dark_theme,
        display::*,
        font_styles::InheritableFont,
        theme::{ThemeBackgroundColor, UiTheme},
        tokens,
    },
    prelude::*,
    ui::Selected,
    ui_widgets::ValueChange,
};

const PADDING: Val = Val::Px(4.);
const SPACING: Val = Val::Px(4.);

use crate::states::AppState;

pub struct LevelEditorPlugin;

impl Plugin for LevelEditorPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(FeathersPlugins)
            .add_sub_state::<EditorMode>()
            .insert_resource(UiTheme(create_dark_theme()))
            .add_systems(OnEnter(AppState::Editor), spawn_editor_ui)
            .add_systems(OnEnter(EditorMode::LevelSettings), spawn_level_settings);
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, SubStates)]
#[source(AppState = AppState::Editor)]
enum EditorMode {
    #[default]
    LevelSettings,
    NoteEditor,
}

impl EditorMode {
    const ALL: [Self; 2] = [Self::LevelSettings, Self::NoteEditor];

    fn to_str(&self) -> &'static str {
        match self {
            EditorMode::LevelSettings => "Level settings",
            EditorMode::NoteEditor => "Note editor",
        }
    }
}

#[derive(Component, Clone, Default)]
struct RootNode;

/// this component represents the editor mode the
/// option in the editor mode selector should be activated
/// when that option is selected
#[derive(Component, Clone, Default)]
struct RepresentEditorMode(EditorMode);

fn editor_ui() -> impl Scene {
    bsn! {
        RootNode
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
        ]
    }
}

fn top_bar() -> impl Scene {
    fn update_editor_state_from_selection(
        event: On<ValueChange<Entity>>,
        mut next_editor_state: ResMut<NextState<EditorMode>>,
        options_query: Query<&RepresentEditorMode>,
    ) {
        if let Ok(represent_editor_mode) = options_query.get(event.value) {
            next_editor_state.set(represent_editor_mode.0);
        }
    }

    let editor_mode_selector_options = Box::new(
        EditorMode::ALL
            .into_iter()
            .map(|editor_mode| -> Box<dyn SceneList> {
                let label = editor_mode.to_str();
                let selector_option_scene = bsn! {
                    @FeathersListRow
                    RepresentEditorMode(editor_mode)
                    Children [
                        @caption(label)
                    ]
                };

                if editor_mode == EditorMode::default() {
                    bsn! { @selector_option_scene Selected }.into()
                } else {
                    selector_option_scene.into()
                }
            })
            .collect::<Vec<_>>(),
    ) as Box<dyn SceneList>;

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
            @flex_spacer()
            --
            @FeathersSelect {
                @options: editor_mode_selector_options,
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
        DespawnOnExit::<EditorMode>(EditorMode::LevelSettings)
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

fn spawn_level_settings(mut commands: Commands, root_node_query: Query<Entity, With<RootNode>>) {
    for root_node_entity in root_node_query {
        let level_settings_entity = commands.spawn_scene(level_settings()).id();

        commands
            .entity(root_node_entity)
            .add_child(level_settings_entity);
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
            @caption(text)
            --
            @flex_spacer()
            --
            @FeathersNumberInput
        ]
    }
}

fn spawn_editor_ui(mut commands: Commands) {
    commands.spawn_scene(editor_ui());
}
