use crate::fortune::content::random_fortune;
use crate::shared::types::{Context, Error};

/// Get a random fortune
#[poise::command(slash_command)]
pub async fn fortune(ctx: Context<'_>) -> Result<(), Error> {
    let fortune = random_fortune();
    ctx.say(format!("🥠 {}", fortune)).await?;
    Ok(())
}
