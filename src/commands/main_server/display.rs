use base64::{Engine, engine::general_purpose::STANDARD};
use libvips::{
    VipsImage,
    ops::{ExtractBandOptions, Kernel, ResizeOptions, extract_band_with_opts, resize_with_opts},
};
use poise::{
    Command, CreateReply,
    serenity_prelude::{Attachment, RoleId},
};

use crate::utils::{Context, Data, Error};

#[poise::command(slash_command, install_context = "Guild", subcommands("text", "image"))]
async fn set_display(_ctx: Context<'_>) -> Result<(), Error> {
    Ok(())
}

/// sets windy's display to have text. (max 16 characters)
#[poise::command(slash_command, install_context = "Guild")]
async fn text(
    ctx: Context<'_>,
    text: String,
    #[description = "hex code or CSS color (like red or purple)"] bg: Option<String>,
    #[description = "a number from 0-4, 0 is the biggest font"] force_font: Option<i32>,
    center_x: Option<bool>,
    center_y: Option<bool>,
) -> Result<(), Error> {
    let client = reqwest::Client::new();
    let mut center = "both";

    if center_x.unwrap_or(true) && !center_y.unwrap_or(true) {
        center = "horz";
    } else if !center_x.unwrap_or(true) && center_y.unwrap_or(true) {
        center = "vert";
    }
    let bg = if let Some(bg) = bg {
        format!("&bg={}", bg)
    } else {
        "".into()
    };

    let force_font = if let Some(force_font) = force_font {
        format!("&font={}", force_font)
    } else {
        "".into()
    };

    let resp = client
        .get(format!(
            "http://breezy.local:51367/set/text?value={}{}{}&center={}",
            text, bg, force_font, center
        ))
        .send()
        .await?;

    ctx.send(CreateReply::new().content(resp.text().await.unwrap_or("error!".into())))
        .await?;

    Ok(())
}

/// sets windy's display to have an image. (it is resized to 16x16)
#[poise::command(slash_command, install_context = "Guild")]
async fn image(ctx: Context<'_>, image: Attachment) -> Result<(), Error> {
    let client = reqwest::Client::new();
    let input = image.download().await?;
    let img = tokio::task::spawn_blocking(move || {
        let img = VipsImage::new_from_buffer(&input, "")?;

        let resized = resize_with_opts(
            &img,
            ((16) as f64 / img.get_width() as f64) as f64,
            &ResizeOptions {
                vscale: ((16) as f64 / img.get_height() as f64) as f64,
                kernel: Kernel::Cubic,
                ..Default::default()
            },
        )?;

        Ok::<Vec<u8>, Error>(
            extract_band_with_opts(
                &resized,
                0,
                &ExtractBandOptions {
                    n: 3,
                    ..Default::default()
                },
            )?
            .image_write_to_buffer(".png")?,
        )
    })
    .await??;

    let resp = client
        .get(format!(
            "http://breezy.local:51367/set/image?base64={}",
            STANDARD
                .encode(img)
                .replace("/", "%2F")
                .replace("+", "%2B")
                .replace("&", "%26")
        ))
        .send()
        .await?;

    ctx.send(CreateReply::new().content(resp.text().await.unwrap_or("error!".into())))
        .await?;

    Ok(())
}

pub fn register() -> Vec<Command<Data, Error>> {
    vec![set_display()]
}
