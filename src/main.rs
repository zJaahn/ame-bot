use std::env;

use ollama_rs::Ollama;
use ollama_rs::generation::completion::request::GenerationRequest;

use serenity::async_trait;
use serenity::model::channel::Message;
use serenity::model::gateway::Ready;
use serenity::prelude::*;

struct Handler;

#[async_trait]
impl EventHandler for Handler {
    async fn message(&self, ctx: Context, msg: Message) {
        if msg.content.contains("Ame") {
            let ollama = Ollama::new("http://ollama-vulkan".to_string(), 11434);
            let model = "huihui_ai/gemma-4-abliterated:12b".to_string();
            let system_prompt = "You Roleplay as the Character Ame from the video game Needy Streamer Overload. I am your partner P-Chan. We are conversing through Discord, a messaging App. Reply to me as if you texting me.".to_string();

            let request = GenerationRequest::system(
                GenerationRequest::new(model, msg.content),
                system_prompt,
            );

            let res = ollama.generate(request).await;

            if let Ok(res) = res {
                if let Err(why) = msg.channel_id.say(&ctx.http, res.response).await {
                    println!("Error sending message: {why:?}");
                }
            }
        }
    }

    async fn ready(&self, _: Context, ready: Ready) {
        println!("{} is connected!", ready.user.name);
    }
}

#[tokio::main]
async fn main() {
    let token = env::var("DISCORD_TOKEN").expect("Expected a token in the environment");
    let intents = GatewayIntents::GUILD_MESSAGES
        | GatewayIntents::DIRECT_MESSAGES
        | GatewayIntents::MESSAGE_CONTENT;

    let mut client = Client::builder(&token, intents)
        .event_handler(Handler)
        .await
        .expect("Err creating client");

    if let Err(why) = client.start().await {
        println!("Client error: {why:?}");
    }
}
