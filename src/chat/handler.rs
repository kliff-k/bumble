use poise::serenity_prelude as serenity;
use poise::FrameworkContext;
use poise::serenity_prelude::FullEvent as Event;
use songbird::input;
use crate::shared::types::{Data, Error};
use crate::shared::db::tts_is_signed;
use crate::voice::utils::{synthesize_to_wav, cleanup_file, find_user_voice_channel};
use super::content::{GREETINGS, PRAISE_KEYWORDS, PRAISE_RESPONSES, REPRIMAND_KEYWORDS, REPRIMAND_RESPONSES, random_from};

pub async fn on_event(
    ctx: &serenity::Context,
    event: &Event,
    _framework: FrameworkContext<'_, Data, Error>,
    _data: &Data,
) -> Result<(), Error> {
    match event {
        Event::Message { new_message } => {
            if new_message.author.bot { return Ok(()); }

            let bot_id = ctx.cache.current_user().id;

            let raw_message = new_message.content.clone();
            let mentions_bot = new_message.mentions.iter().any(|u| u.id == bot_id)
                || raw_message.contains(&format!("<@{}>", bot_id.get()))
                || raw_message.contains(&format!("<@!{}>", bot_id.get()));

            if mentions_bot {
                let lower_case_message = raw_message.to_lowercase();

                // Determine response based on content arrays
                let reply = if PRAISE_KEYWORDS.iter().any(|k| lower_case_message.contains(k)) {
                    random_from(PRAISE_RESPONSES).to_string()
                } else if REPRIMAND_KEYWORDS.iter().any(|k| lower_case_message.contains(k)) {
                    random_from(REPRIMAND_RESPONSES).to_string()
                } else if lower_case_message.contains("help") {
                    "Need help? Try /help to see what I can do.".to_string()
                } else {
                    let greet = random_from(GREETINGS);
                    format!("{} {}", greet, new_message.author.display_name())
                };

                let _ = new_message.channel_id.say(ctx, reply).await;
            }

            if let Some(guild_id) = new_message.guild_id {
                if let Ok(serenity::Channel::Guild(gchan)) = new_message.channel_id.to_channel(ctx).await {
                    let is_voice_text = matches!(gchan.kind, serenity::ChannelType::Voice);
                    if is_voice_text {
                        let author_vc = find_user_voice_channel(ctx, guild_id, new_message.author.id).await;
                        if author_vc == Some(gchan.id) {
                            if tts_is_signed(new_message.author.id.get() as i64, guild_id.get() as i64)? {
                                if let Some(manager) = songbird::get(ctx).await {
                                    if let Some(call_lock) = manager.get(guild_id) {
                                        let content = new_message.content.trim();
                                        if !content.is_empty() && !content.starts_with('/') {
                                            let max = 240usize;
                                            let text = if content.len() > max { &content[..max] } else { content };
                                            match synthesize_to_wav(text).await {
                                                Ok(path) => {
                                                    {
                                                        let mut call = call_lock.lock().await;
                                                        let src = input::File::new(path.clone());
                                                        let _track = call.play_input(src.into());
                                                        let _ = _track.set_volume(1.0);
                                                    }
                                                    cleanup_file(path).await;
                                                }
                                                Err(e) => tracing::warn!("TTS synthesis failed: {}", e),
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        _ => {}
    }

    Ok(())
}