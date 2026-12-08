mod data;
mod editor;
mod selector;

use std::{path::PathBuf, time::Duration};

use bevy::{prelude::*, time::Stopwatch};
use serde::{Deserialize, Serialize};

use crate::{
    WINDOW_HEIGHT,
    error::ErrorSender,
    level::{
        data::{LevelData, LevelDataPlugin},
        editor::LevelEditorPlugin,
        selector::LevelSelectorPluging,
    },
    settings::{KeybindAction, Keybinds},
    states::AppState,
};

/// Really hard to explain for me what i did but the hit place is
/// like if you divide the window height to three sections and decide to
/// make the line between the middle and bottom section and use that as a hit place.
///
/// it is subtracted by half of the window height because the camera is
/// focusing on the center point
const HIT_PLACE: f32 = WINDOW_HEIGHT / 3. - WINDOW_HEIGHT / 2.;

const DEFAULT_COLUMN_SPEED: f32 = 150.;

pub struct MyLevelPlugin;

impl Plugin for MyLevelPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((LevelDataPlugin, LevelEditorPlugin, LevelSelectorPluging))
            .add_message::<WrongPress>()
            .init_resource::<InLevelTime>()
            .init_resource::<InLevelTime>()
            .add_systems(OnEnter(AppState::InGame), setup_level)
            .add_systems(
                FixedUpdate,
                (
                    update_note_translation,
                    check_for_note_presses,
                    despawn_pressed_notes,
                )
                    .run_if(in_state(AppState::InGame))
                    .chain(),
            );
    }
}

#[derive(Clone, PartialEq, Eq, Hash, Debug, Default, SubStates)]
#[source(AppState = AppState::InGame)]
struct PlayingLevelState(Option<PathBuf>);

/// this is for when u press while there isnt any notes in range
#[derive(Message)]
struct WrongPress;

#[derive(Resource, Default)]
struct InLevelTime(Stopwatch);

#[derive(Component)]
struct NoteColumn {
    id: u8,
    speed: f32,
}

#[derive(Component)]
struct NoteTimestamp(Duration);

#[derive(Component, Deserialize, Serialize, Clone, Copy)]
enum NoteType {
    Tapping,
    Holding(Duration),
}

#[derive(Component, PartialEq, Eq)]
enum NoteState {
    None,
    Pressed,
    Missed,
}

fn setup_level(
    mut commands: Commands,

    error_channel: Res<ErrorSender>,

    level_data_opt: Option<Res<LevelData>>,
    playing_level_state: Res<State<PlayingLevelState>>,

    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let level_data = match (&level_data_opt, &playing_level_state.0) {
        (None, None) => todo!(),
        (None, Some(path_buf)) => &match LevelData::load(&path_buf) {
            Ok(level_data) => level_data,
            Err(error) => {
                let _ = error_channel.send(Box::new(error));

                return;
            }
        },
        (Some(level_data), _) => &level_data,
    };

    let hit_place_shape = meshes.add(
        ConvexPolygon::new([
            vec2(-350., 0.),
            vec2(-320., 2.5),
            vec2(320., 2.5),
            vec2(350., 0.),
            vec2(320., -2.5),
            vec2(-320., -2.5),
        ])
        .expect("the hit place shape is defined wrong"),
    );

    let hit_place_material = materials.add(Color::WHITE);

    commands.spawn((
        Transform::from_xyz(0., HIT_PLACE, 0.),
        Mesh2d(hit_place_shape),
        MeshMaterial2d(hit_place_material),
    ));

    // defines the shape of the note.
    //
    // which is a wide hexagon.
    let note_shape = meshes.add(
        ConvexPolygon::new([
            vec2(-40., 0.),
            vec2(-30., 15.),
            vec2(30., 15.),
            vec2(40., 0.),
            vec2(30., -15.),
            vec2(-30., -15.),
        ])
        .expect("The note shape is defined wrong"),
    );

    let note_material = materials.add(Color::WHITE);

    for (column_id, column) in level_data.columns.iter().enumerate() {
        commands
            .spawn((
                Transform::default(),
                NoteColumn {
                    id: column_id as u8,
                    speed: column.speed,
                },
                Visibility::Visible,
            ))
            .with_children(|child_cmd| {
                column.tapping_notes.iter().for_each(|timestamp| {
                    child_cmd.spawn((
                        Transform::default(),
                        Mesh2d(note_shape.clone()),
                        MeshMaterial2d(note_material.clone()),
                        NoteState::None,
                        NoteTimestamp(*timestamp),
                        NoteType::Tapping,
                    ));
                });

                column
                    .holding_notes
                    .iter()
                    .for_each(|(timestamp, holding_duration)| {
                        child_cmd.spawn((
                            Transform::default(),
                            Mesh2d(note_shape.clone()),
                            MeshMaterial2d(note_material.clone()),
                            NoteState::None,
                            NoteTimestamp(*timestamp),
                            NoteType::Holding(*holding_duration),
                        ));
                    });
            });
    }
}

fn update_note_translation(
    time: Res<Time>,
    mut in_level_time: ResMut<InLevelTime>,

    column_query: Query<(&Children, &NoteColumn)>,
    mut note_query: Query<(&mut Transform, &NoteTimestamp)>,
) {
    in_level_time.0.tick(time.delta());

    for (children, column) in column_query {
        for child in children {
            if let Ok((mut note_transform, note_timestamp)) = note_query.get_mut(*child) {
                note_transform.translation.y = (note_timestamp.0.as_secs_f32()
                    - in_level_time.0.elapsed_secs())
                    * column.speed
                    + HIT_PLACE;
            }
        }
    }
}

fn check_for_note_presses(
    mut wrong_press_writer: MessageWriter<WrongPress>,

    input: Res<ButtonInput<KeyCode>>,
    keybinds: Res<Keybinds>,

    column_query: Query<(&Children, &NoteColumn)>,
    mut note_query: Query<(&mut NoteState, &Transform), With<NoteType>>,
) {
    for (children, column) in column_query {
        let is_just_pressed =
            keybinds.is_keybind_just_pressed(&KeybindAction::PressNote(column.id), &input);

        let mut is_any_note_in_range = false;

        for child in children {
            if let Ok((mut note_state, note_transform)) = note_query.get_mut(*child) {
                let note_hitplace_diff = note_transform.translation.y - HIT_PLACE;

                if note_hitplace_diff.abs() <= 17.5 && is_just_pressed {
                    is_any_note_in_range = true;

                    if is_just_pressed {
                        *note_state = NoteState::Pressed;
                    }
                }

                if note_hitplace_diff < -17.5 && *note_state != NoteState::Pressed {
                    *note_state = NoteState::Missed;
                }
            }
        }

        // if there isnt any note in range and the key for the column is pressed send a
        // message that a wrong press has happened.
        if !is_any_note_in_range && is_just_pressed {
            wrong_press_writer.write(WrongPress);
        }
    }
}

fn despawn_pressed_notes(mut commands: Commands, query: Query<(Entity, &NoteState)>) {
    for (entity, note_state) in query {
        if *note_state == NoteState::Pressed {
            commands.entity(entity).despawn();
        }
    }
}
