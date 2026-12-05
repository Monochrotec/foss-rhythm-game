use bevy::{
    feathers::{
        constants::{
            fonts,
            size::{HEADER_FONT, MEDIUM_FONT},
        },
        containers::*,
        controls::*,
        display::*,
        font_styles::InheritableFont,
        theme::{ThemeBackgroundColor, ThemeBorderColor},
        tokens,
    },
    prelude::*,
    ui::Selected,
    ui_widgets::{Activate, ValueChange},
};

const PADDING: Val = Val::Px(4.);
const SPACING: Val = Val::Px(4.);
const BORDER: Val = Val::Px(1.);
const BORDER_RADIUS: Val = Val::Px(5.);

use crate::{
    level::data::LevelData,
    states::{AppState, EditingLevelState},
};

pub struct LevelEditorPlugin;

impl Plugin for LevelEditorPlugin {
    fn build(&self, app: &mut App) {
        app.add_sub_state::<EditorMode>()
            .add_systems(
                OnEnter(AppState::Editor),
                (setup_level_data, spawn_editor_ui).chain(),
            )
            .add_systems(OnEnter(EditorMode::LevelSettings), spawn_level_settings)
            .add_systems(
                Update,
                sync_column_speed_modifier.run_if(in_state(EditorMode::LevelSettings)),
            );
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
    bsn! {
        Node {
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Start,
            border: UiRect::bottom(BORDER),
            padding: PADDING,
            column_gap: SPACING,
            width: percent(100),
            height: px(32),
        }
        ThemeBorderColor(tokens::MENU_BORDER)
        ThemeBackgroundColor(tokens::MENU_BG)
        Children [
            @file_action_popup_button()
            --
            @flex_spacer()
            --
            @editor_mode_selector()
        ]
    }
}

fn file_action_popup_button() -> impl Scene {
    bsn! {
        @FeathersMenu
        Children [
            @FeathersMenuButton {
                @caption: bsn! { @caption("File") }
            }
            Node {
                width: px(100),
                height: percent(100),
            }
            --
            @file_action_popup()
        ]
    }
}

fn file_action_popup() -> impl Scene {
    fn new_level_data(_: On<Activate>, mut commands: Commands) {
        commands.insert_resource(LevelData::new("Unnamed".into()));
    }

    fn open_level_data(_: On<Activate>) {}

    bsn! {
        @FeathersMenuPopup
        Children [
            @FeathersMenuItem {
                @caption: bsn! { @caption("New") }
            }
            on(new_level_data)
            --
            @FeathersMenuItem {
                @caption: bsn! { @caption("Open") }
            }
            on(|_: On<Activate>| {
                info!("Unimplemented");
            })
            --
            @FeathersMenuDivider
            --
            @FeathersMenuItem {
                @caption: bsn! { @caption("Save") }
            }
            on(|_: On<Activate>| {
                info!("Unimplemented");
            })
            --
            @FeathersMenuItem {
                @caption: bsn! { @caption("Save As") }
            }
            on(|_: On<Activate>| {
                info!("Unimplemented");
            })
        ]
    }
}

fn editor_mode_selector() -> impl Scene {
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
        @FeathersSelect {
            @options: editor_mode_selector_options,
        }
        Node {
            height: percent(100),
            width: px(200),
        }
        on(update_editor_state_from_selection)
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
            @all_column_speed_settings()
            Node {
                width: percent(25),
                height: percent(100),
            }
        ]
    }
}

fn all_column_speed_settings() -> impl Scene {
    bsn! {
        @themed_widget("Column speeds")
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
    }
}

fn column_speed_settings(column_id: usize) -> impl Scene {
    fn on_value_change(
        event: On<ValueChange<f32>>,
        mut level_data: ResMut<LevelData>,
        column_speed_modifier_query: Query<&ColumnSpeedModifier>,
    ) {
        if let Ok(ColumnSpeedModifier(column_id)) = column_speed_modifier_query.get(event.source) {
            level_data.columns[*column_id].speed = event.value;
        }
    }

    let column_id_string = column_id.to_string();

    bsn! {
        @themed_widget_inner()
        Node {
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            column_gap: SPACING,
            width: percent(100),
        }
        InheritableFont {
            font: fonts::REGULAR
            font_size: MEDIUM_FONT,
        }
        Children [
            @caption(column_id_string)
            --
            @FeathersNumberInput
            ColumnSpeedModifier(column_id)
            NumberInputPrecision(1)
            HardLimit::f32(0. ..=750.)
            Node {
                flex_grow: 1.,
            }
            on(on_value_change)
        ]
    }
}

fn themed_widget(title: &'static str) -> impl Scene {
    bsn! {
        Node {
            align_items: AlignItems::Start,
            justify_content: JustifyContent::Start,
            flex_direction: FlexDirection::Column,
            border: BORDER,
            border_radius: BORDER_RADIUS,
        }
        ThemeBorderColor(tokens::MENU_BORDER)
        ThemeBackgroundColor(tokens::MENU_BG)
        Children [
            Node {
                align_items: AlignItems::Start,
                justify_content: JustifyContent::Center,
                flex_direction: FlexDirection::Column,
                padding: PADDING,
                height: px(24),
                width: percent(100),
            }
            ThemeBackgroundColor(tokens::MENU_BORDER)
            InheritableFont {
                font: fonts::REGULAR
                font_size: HEADER_FONT,
            }
            Children [
                @caption(title)
            ]
        ]
    }
}

fn themed_widget_inner() -> impl Scene {
    bsn! {
        Node {
            padding: PADDING,
        }
    }
}

#[derive(Component, Clone, Default)]
struct ColumnSpeedModifier(usize);

fn setup_level_data(editing_level_state: Res<State<EditingLevelState>>, mut commands: Commands) {
    commands.insert_resource(match &**editing_level_state {
        EditingLevelState::New => LevelData::new("eee".into()),
        EditingLevelState::AlreadyExisting(path_buf) => {
            if let Ok(level_data) = LevelData::load(path_buf) {
                level_data
            } else {
                return;
            }
        }
    });
}

fn spawn_level_settings(mut commands: Commands, root_node_query: Query<Entity, With<RootNode>>) {
    for root_node_entity in root_node_query {
        let level_settings_entity = commands.spawn_scene(level_settings()).id();

        commands
            .entity(root_node_entity)
            .add_child(level_settings_entity);
    }
}

fn sync_column_speed_modifier(
    mut commands: Commands,
    level_data: Res<LevelData>,
    column_speed_modifier_query: Query<(Entity, &ColumnSpeedModifier)>,
) {
    for (column_id, column_data) in level_data.columns.iter().enumerate() {
        for (entity, column_speed_modifier) in column_speed_modifier_query {
            if column_id == column_speed_modifier.0 {
                commands
                    .entity(entity)
                    .insert_if_neq(NumberInputValue::F32(column_data.speed));
            }
        }
    }
}

fn spawn_editor_ui(mut commands: Commands) {
    commands.spawn_scene(editor_ui());
}
