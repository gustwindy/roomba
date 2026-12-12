use poise::Command;

mod moderation;
mod verification;

use crate::utils::{Data, Error};
pub fn get() -> Vec<Command<Data, Error>> {
    let mut commands: Vec<Command<Data, Error>> = vec![];

    commands.extend(moderation::register());
    commands.extend(verification::register());

    return commands;
}
