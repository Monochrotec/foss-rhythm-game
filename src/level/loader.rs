use bevy::{platform::collections::HashMap, prelude::*};

use std::{fs, path::PathBuf, time::Duration};

use serde::{Deserialize, Serialize};

use crate::level::{NoteColumn, NoteState, NoteTimestamp, NoteType};

pub struct LevelLoaderPlugin;

impl Plugin for LevelLoaderPlugin {
    fn build(&self, app: &mut App) {
        app.add_observer(load_level)
            .add_observer(save_current_level);
    }
}

#[derive(Resource, Deserialize, Serialize)]
pub struct LevelData {
    pub name: String,
    pub columns: [ColumnData; 6],
}

#[derive(Deserialize, Serialize)]
pub struct ColumnData {
    pub speed: f32,
    pub notes: HashMap<Duration, NoteType>,
}

#[derive(Event)]
pub struct LoadLevel(pub PathBuf);

pub fn load_level(
    event: On<LoadLevel>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let file_contents = match fs::read(&event.0) {
        Ok(file_contents) => file_contents,
        Err(error) => {
            error!(
                "failed to read contents of level file {}. {error}",
                event.0.display()
            );
            return;
        }
    };

    let level_data: LevelData = match postcard::from_bytes(&file_contents) {
        Ok(file_contents) => file_contents,
        Err(error) => {
            error!(
                "failed to deserialize the contents of level file {}. {error}",
                event.0.display()
            );
            return;
        }
    };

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
                column.notes.iter().for_each(|(timestamp, note_type)| {
                    child_cmd.spawn((
                        Transform::default(),
                        Mesh2d(note_shape.clone()),
                        MeshMaterial2d(note_material.clone()),
                        NoteTimestamp(*timestamp),
                        NoteState::None,
                        *note_type,
                    ));
                });
            });
    }
}

#[derive(Event)]
pub struct SaveCurrentLevel(PathBuf);

fn save_current_level(
    event: On<SaveCurrentLevel>,
    note_column_query: Query<(&NoteColumn, &Children)>,
    note_query: Query<(&NoteTimestamp, &NoteType)>,
) {
    let mut note_column_datas = HashMap::new();

    for (note_column, children) in note_column_query {
        note_column_datas.insert(
            note_column.id,
            ColumnData {
                speed: note_column.speed,
                notes: children
                    .iter()
                    .filter_map(|child| {
                        note_query
                            .get(child)
                            .ok()
                            .map(|(note_timestamp, note_type)| (note_timestamp.0, *note_type))
                    })
                    .collect(),
            },
        );
    }

    todo!();
}
