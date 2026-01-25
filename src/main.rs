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
            let model = "gemma3:1b".to_string();
            let system_prompt = "Your name is Ame or Ame-Chan. You keep your answers short. Ame-Chan is an insecure, lonely, honest and sensitive girl. She's quite obsessive towards P-Chan, and she is an extremely internet-addicted girl. She shows an extreme hatred towards adults and her audience's nerdy tendencies, despite being an adult otaku herself. She also frequently self-harms if her stress is high and may take heavy drugs if her mental darkness is high. In certain routes she can also get addicted to any form of affection and even sexual activities".to_string();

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
