use std::path::PathBuf;

use bevy::{
    feathers::{
        constants::{fonts, size::MEDIUM_FONT},
        containers::*,
        controls::*,
        display::*,
        font_styles::InheritableFont,
        theme::{ThemeBackgroundColor, ThemeBorderColor},
        tokens,
    },
    prelude::*,
    text::{EditableText, TextEdit, TextEditChange},
    ui::Selected,
    ui_widgets::{Activate, ValueChange},
};

const PADDING: Val = Val::Px(4.);
const SPACING: Val = Val::Px(4.);
const BORDER: Val = Val::Px(1.);

use crate::{
    level::data::{LevelData, MetaData, OpenLevelData, SaveLevelData},
    states::{AppState, MainMenuState},
};

pub struct LevelEditorPlugin;

impl Plugin for LevelEditorPlugin {
    fn build(&self, app: &mut App) {
        app.add_sub_state::<EditorMode>()
            .add_sub_state::<EditingLevelState>()
            .add_systems(
                OnEnter(AppState::Editor),
                (setup_level_data, spawn_editor_ui).chain(),
            )
            .add_systems(OnEnter(EditorMode::LevelSettings), spawn_level_settings)
            .add_systems(
                Update,
                (sync_column_speed_modifier, sync_metadata_text_inputs)
                    .run_if(in_state(EditorMode::LevelSettings)),
            );
    }
}

#[derive(Clone, PartialEq, Eq, Hash, Debug, Default, Deref, SubStates)]
#[source(AppState = AppState::Editor)]
pub struct EditingLevelState(pub Option<PathBuf>);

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
struct RootEditorNode;

/// this component represents the editor mode the
/// option in the editor mode selector should be activated
/// when that option is selected
#[derive(Component, Clone, Default)]
struct RepresentEditorMode(EditorMode);

fn editor_ui() -> impl Scene {
    bsn! {
        DespawnOnExit::<AppState>(AppState::Editor)
        RootEditorNode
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
    fn quit(
        _: On<Activate>,
        mut next_app_state: ResMut<NextState<AppState>>,
        mut next_main_menu_state: ResMut<NextState<MainMenuState>>,
    ) {
        next_app_state.set(AppState::MainMenu);
        next_main_menu_state.set(MainMenuState::LevelSelector);
    }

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
            @file_action_popup()
            --
            @flex_spacer()
            --
            @editor_mode_selector()
            --
            @FeathersButton {
                @caption: bsn! { @caption("Quit") }
            }
            on(quit)
        ]
    }
}

fn file_action_popup() -> impl Scene {
    fn new(
        _: On<Activate>,
        mut commands: Commands,
        mut next_editing_level_state: ResMut<NextState<EditingLevelState>>,
    ) {
        commands.insert_resource(LevelData::default());
        next_editing_level_state.set(EditingLevelState(None));
    }

    fn open(_: On<Activate>, mut commands: Commands) {
        commands.trigger(OpenLevelData);
    }

    fn save(_: On<Activate>, mut commands: Commands) {
        commands.trigger(SaveLevelData::Save);
    }

    fn save_as(_: On<Activate>, mut commands: Commands) {
        commands.trigger(SaveLevelData::SaveAs);
    }

    bsn! {
        @FeathersMenu
        Children [
            @FeathersMenuButton {
                @caption: bsn! { @caption("File") }
            }
            Node {
                height: percent(100)
            }
            --
            @FeathersMenuPopup
            Children [
                @FeathersMenuItem {
                    @caption: bsn! { @caption("New") }
                }
                on(new)
                --
                @FeathersMenuItem {
                    @caption: bsn! { @caption("Open") }
                }
                on(open)
                --
                @FeathersMenuDivider
                --
                @FeathersMenuItem {
                    @caption: bsn! { @caption("Save") }
                }
                on(save)
                --
                @FeathersMenuItem {
                    @caption: bsn! { @caption("Save as") }
                }
                on(save_as)
            ]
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
            align_items: AlignItems::Start,
            justify_content: JustifyContent::Start,
            flex_direction: FlexDirection::Column,
            padding: PADDING,
            row_gap: SPACING,
            width: percent(100),
        }
        Children [
            @metadata_settings()
            Node {
                width: percent(100)
            }
            --
            @all_column_speed_settings()
            Node {
                width: percent(100)
            }
        ]
    }
}

#[derive(Component, Clone, Default)]
struct MusicNameTextInput;

#[derive(Component, Clone, Default)]
struct MusicArtistTextInput;

#[derive(Component, Clone, Default)]
struct LevelCreatorTextInput;

fn metadata_settings() -> impl Scene {
    bsn! {
        @pane()
        Children [
            @pane_header()
            Children [
                @label ("Metadata")
            ]
            --
            @pane_body()
            Node {
                flex_direction: FlexDirection::Row,
                column_gap: SPACING,
            }
            Children [
                @metadata_text_input("Music name", bsn! { MusicNameTextInput })
                --
                @metadata_text_input("Music artist", bsn! { MusicArtistTextInput })
                --
                @metadata_text_input("Level creator", bsn! { LevelCreatorTextInput })
            ]
        ]
    }
}

fn metadata_text_input(label: &'static str, for_what_data: impl Scene) -> impl Scene {
    fn apply_text_edits(
        _: On<TextEditChange>,
        mut level_data: ResMut<LevelData>,
        music_name_editable_text: Single<&EditableText, With<MusicNameTextInput>>,
        music_artist_editable_text: Single<&EditableText, With<MusicArtistTextInput>>,
        level_creator_editable_text: Single<&EditableText, With<LevelCreatorTextInput>>,
    ) {
        let new_metadata = MetaData {
            music_name: music_name_editable_text.value().to_string(),
            music_artist: music_artist_editable_text.value().to_string(),
            level_creator: level_creator_editable_text.value().to_string(),
        };

        if level_data.metadata != new_metadata {
            level_data.metadata = new_metadata;
        }
    }

    bsn! {
        Node {
            flex_grow: 1.
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            column_gap: SPACING,
        }
        InheritableFont {
            font: fonts::REGULAR
            font_size: MEDIUM_FONT,
        }
        Children [
            @caption(label)
            --
            @FeathersTextInputContainer
            Children [
                @FeathersTextInput
                @for_what_data
                on(apply_text_edits)
            ]
        ]
    }
}

fn all_column_speed_settings() -> impl Scene {
    bsn! {
        @pane()
        Children [
            @pane_header()
            Children [
                @label ("Column speeds")
            ]
            --
            @pane_body()
            Node {
                flex_direction: FlexDirection::Row,
                column_gap: SPACING,
            }
            Children [
                Node {
                    flex_grow: 1.,
                    flex_direction: FlexDirection::Column,
                    row_gap: SPACING,
                }
                Children [
                    @column_speed_settings(0)
                    --
                    @column_speed_settings(1)
                    --
                    @column_speed_settings(2)
                ]
                --
                Node {
                    flex_grow: 1.,
                    flex_direction: FlexDirection::Column,
                    row_gap: SPACING,
                }
                Children [
                    @column_speed_settings(3)
                    --
                    @column_speed_settings(4)
                    --
                    @column_speed_settings(5)
                ]
            ]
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

#[derive(Component, Clone, Default)]
struct ColumnSpeedModifier(usize);

fn setup_level_data(mut commands: Commands) {
    commands.insert_resource(LevelData::default());
}

fn spawn_level_settings(
    mut commands: Commands,
    root_node_query: Query<Entity, With<RootEditorNode>>,
) {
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
    if level_data.is_changed() {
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
}

fn sync_metadata_text_inputs(
    level_data: Res<LevelData>,
    mut music_name_editable_text: Single<
        &mut EditableText,
        (
            With<MusicNameTextInput>,
            Without<MusicArtistTextInput>,
            Without<LevelCreatorTextInput>,
        ),
    >,
    mut music_artist_editable_text: Single<
        &mut EditableText,
        (
            Without<MusicNameTextInput>,
            With<MusicArtistTextInput>,
            Without<LevelCreatorTextInput>,
        ),
    >,
    mut level_creator_editable_text: Single<
        &mut EditableText,
        (
            Without<MusicNameTextInput>,
            Without<MusicArtistTextInput>,
            With<LevelCreatorTextInput>,
        ),
    >,
) {
    if level_data.is_changed() {
        music_name_editable_text.queue_edit(TextEdit::SelectAll);
        music_name_editable_text.queue_edit(TextEdit::Insert(
            level_data.metadata.music_name.as_str().into(),
        ));

        music_artist_editable_text.queue_edit(TextEdit::SelectAll);
        music_artist_editable_text.queue_edit(TextEdit::Insert(
            level_data.metadata.music_artist.as_str().into(),
        ));

        level_creator_editable_text.queue_edit(TextEdit::SelectAll);
        level_creator_editable_text.queue_edit(TextEdit::Insert(
            level_data.metadata.level_creator.as_str().into(),
        ));
    }
}

fn spawn_editor_ui(mut commands: Commands) {
    commands.spawn_scene(editor_ui());
}
