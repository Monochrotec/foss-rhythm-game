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
        app.init_resource::<ErrorChannel>()
            .add_systems(Update, handle_errors);
    }
}

pub type ErrorSender = Sender<Box<dyn std::error::Error + Send>>;
type ErrorReciever = Receiver<Box<dyn std::error::Error + Send>>;

#[derive(Resource)]
pub struct ErrorChannel {
    pub sender: ErrorSender,
    receiver: ErrorReciever,
}

impl Default for ErrorChannel {
    fn default() -> Self {
        let (sender, receiver) = crossbeam_channel::unbounded();

        Self { sender, receiver }
    }
}

fn handle_errors(mut commands: Commands, channel: Res<ErrorChannel>) {
    for error in channel.receiver.try_iter() {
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
