use poise::{
    Command, CreateReply,
    serenity_prelude::{Color, CreateEmbed, CreateMessage, Member, Mentionable},
};

use crate::utils::{Context, Data, Error, is_owner};
#[poise::command(slash_command, subcommands("ban"), install_context = "Guild")]
async fn m(_ctx: Context<'_>) -> Result<(), Error> {
    Ok(())
}

/// ban
#[poise::command(slash_command, install_context = "Guild", check = "is_owner")]
async fn ban(
    ctx: Context<'_>,
    user: Member,
    #[description = "will still DM the user, but wont tell everybody"] silent: Option<bool>,
    reason: Option<String>,
) -> Result<(), Error> {
    let embed = CreateEmbed::new()
        .color(Color::DARK_RED)
        .description(reason.unwrap_or("no reason was given".into()).replace("\\n", "\n"))
        .title("banned from windy's server.").image("https://cdn.discordapp.com/attachments/1465548194065682474/1537852379658059796/ughh_i_love_sabi_somuchhhhh.gif");

    user.user
        .dm(
            ctx.http(),
            CreateMessage::new().content("banned").embed(embed.clone()),
        )
        .await?;

    user.ban(ctx.http(), 0).await?;

    ctx.send(
        CreateReply::new()
            .content(format!("banned {}", user.mention()))
            .embed(embed.clone())
            .ephemeral(silent.unwrap_or(false)),
    )
    .await?;
    Ok(())
}

pub fn register() -> Vec<Command<Data, Error>> {
    vec![m()]
}
