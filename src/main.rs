use std::env;

use poise::serenity_prelude as serenity;
use tracing::{error, info};

use bumble::chat::handler::on_event;
use bumble::shared::commands::help;
use bumble::fortune::commands::fortune;
use bumble::shared::scheduler::setup_daily_flavor_scheduler;
use bumble::shared::types::{Data, Error};
use bumble::shared::db::init_db;
use songbird::SerenityInit;

#[tokio::main]
async fn main() -> Result<(), Error> {
    dotenv::dotenv().ok();

    let token = env::var("DISCORD_TOKEN").expect("Expected a token in the environment");
    // let recipe_channel_id = env::var("DAILY_RECIPE_CHANNEL_ID")
    //     .expect("Expected DAILY_RECIPE_CHANNEL_ID in the environment")
    //     .parse::<u64>()
    //     .expect("DAILY_RECIPE_CHANNEL_ID must be a valid number");
    // let recipe_channel = serenity::ChannelId::new(recipe_channel_id);
    //
    // let reminder_channel_id = env::var("DAILY_REMINDER_CHANNEL_ID")
    //     .expect("Expected DAILY_REMINDER_CHANNEL_ID in the environment")
    //     .parse::<u64>()
    //     .expect("DAILY_REMINDER_CHANNEL_ID must be a valid number");
    // let reminder_channel = serenity::ChannelId::new(reminder_channel_id);

    // let schedule_str = env::var("DAILY_RECIPE_SCHEDULE")
    //     .expect("Expected DAILY_RECIPE_SCHEDULE in the environment");

    let flavor_channel_id = env::var("DAILY_FLAVOR_CHANNEL_ID")
        .expect("Expected DAILY_FLAVOR_CHANNEL_ID in the environment")
        .parse::<u64>()
        .expect("DAILY_FLAVOR_CHANNEL_ID must be a valid number");
    let flavor_channel = serenity::ChannelId::new(flavor_channel_id);

    let flavor_schedule_str = env::var("DAILY_FLAVOR_SCHEDULE").expect("Expected DAILY_FLAVOR_SCHEDULE in the environment");

    init_db()?;

    let framework = poise::Framework::builder()
        .options(poise::FrameworkOptions {
            commands: vec![help(), fortune()],
            event_handler: |ctx, event, framework, data| {
                Box::pin(async move {
                    if let Err(e) = on_event(ctx, event, framework, data).await {
                        error!("Chat event handler error: {e}");
                    }
                    Ok(())
                })
            },
            ..Default::default()
        })
        .setup(move |ctx, _ready, framework| {
            // let schedule = schedule_str.clone();
            let flavor_schedule = flavor_schedule_str.clone();
            Box::pin(async move {
                info!("Registering commands globally...");
                poise::builtins::register_globally(ctx, &framework.options().commands).await?;
                info!("Logged in as {}", _ready.user.name);

                // setup_daily_recipe_scheduler(ctx, &schedule, recipe_channel).await?;
                setup_daily_flavor_scheduler(ctx, &flavor_schedule, flavor_channel).await?;
                // setup_reminder_scheduler(ctx, reminder_channel).await?;

                Ok(Data {})
            })
        })
        .build();

    let intents = serenity::GatewayIntents::non_privileged()
        | serenity::GatewayIntents::MESSAGE_CONTENT
        | serenity::GatewayIntents::GUILD_VOICE_STATES;
    let mut client = serenity::ClientBuilder::new(token, intents)
        .register_songbird()
        .framework(framework)
        .await?;

    info!("Starting the bot...");
    if let Err(why) = client.start_autosharded().await {
        error!("Client error: {:?}", why);
    }

    Ok(())
}