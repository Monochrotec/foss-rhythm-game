use bevy::{
    prelude::*,
    tasks::{Task, futures_lite::future},
};

pub trait AsyncErrorAppExt {
    fn register_result_type<T, E>(&mut self) -> &mut Self
    where
        T: Send + 'static,
        E: std::error::Error + Send + 'static;
}

impl AsyncErrorAppExt for App {
    fn register_result_type<T, E>(&mut self) -> &mut Self
    where
        T: Send + 'static,
        E: std::error::Error + Send + 'static,
    {
        self.add_systems(Update, poll_for_errorable_tasks::<T, E>)
    }
}

#[derive(Component)]
pub struct ErrorableTask<T, E>(pub Task<Result<T, E>>)
where
    T: Send,
    E: std::error::Error + Send;

fn poll_for_errorable_tasks<T, E>(
    mut commands: Commands,
    mut tasks: Query<(Entity, &mut ErrorableTask<T, E>)>,
) where
    T: Send + 'static,
    E: std::error::Error + Send + 'static,
{
    for (entity, mut errorable_task) in tasks.iter_mut() {
        if let Some(result) = future::block_on(future::poll_once(&mut errorable_task.0)) {
            match result {
                Ok(_) => todo!(),
                Err(error) => error!("{error}"),
            }

            commands.entity(entity).despawn();
        }
    }
}
