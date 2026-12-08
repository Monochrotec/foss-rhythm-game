use bevy::{
    feathers::{
        controls::{FeathersDialog, FeathersDialogBody, FeathersDialogClose, FeathersDialogHeader},
        display::caption,
    },
    prelude::*,
    ui_widgets::RequestClose,
};
use crossbeam_channel::{Receiver, Sender};

pub struct MyErrorHandlerPlugin;

impl Plugin for MyErrorHandlerPlugin {
    fn build(&self, app: &mut App) {
        let (sender, receiver) = crossbeam_channel::unbounded();

        app.insert_resource(ErrorSender(sender))
            .insert_resource(ErrorReceiver(receiver))
            .add_systems(Update, handle_errors);
    }
}

#[derive(Resource, Clone, Deref)]
pub struct ErrorSender(Sender<Box<dyn std::fmt::Display + Send>>);

#[derive(Resource)]
struct ErrorReceiver(Receiver<Box<dyn std::fmt::Display + Send>>);

fn handle_errors(mut commands: Commands, error_receiver: Res<ErrorReceiver>) {
    for error in error_receiver.0.try_iter() {
        commands.spawn_scene(error_dialog(error.to_string()));
        error!("{error}");
    }
}

fn error_dialog(error_text: String) -> impl Scene {
    bsn! {
        @FeathersDialog {
            @width: percent(50),
            @contents: bsn_list! {
                @FeathersDialogHeader
                Children [
                    @caption("Error")
                    --
                    @FeathersDialogClose
                ]
                --
                @FeathersDialogBody
                Children [
                    @caption(error_text)
                ]
            },
        }
        on(|event: On<RequestClose>, mut commands: Commands| {
            commands.entity(event.event_target()).despawn();
        })
    }
}
