use bevy::prelude::*;
use crossbeam_channel::{Receiver, Sender};

pub struct MyErrorHandlerPlugin;

impl Plugin for MyErrorHandlerPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<ErrorChannel>();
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

fn handle_errors(channel: Res<ErrorChannel>) {
    for error in channel.receiver.try_iter() {
        error!("{error}");
    }
}
