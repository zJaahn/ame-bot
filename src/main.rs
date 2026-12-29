mod history;
mod split;

use std::env;
use std::error::Error;

use ollama_rs::Ollama;
use ollama_rs::generation::chat::ChatMessage;
use ollama_rs::generation::chat::request::ChatMessageRequest;
use ollama_rs::models::ModelOptions;

use serenity::async_trait;
use serenity::model::channel::Message;
use serenity::model::gateway::Ready;
use serenity::prelude::*;

use crate::history::History;
use crate::split::split_message;

const MODEL: &str = "huihui_ai/gemma-4-abliterated:12b";
const SYSTEM_PROMPT: &str = "You Roleplay as the Character Ame from the video game Needy Streamer Overload. I am your partner P-Chan. We are conversing through Discord, a messaging App. Keep your replies short, like you are texting me.";
/// How many earlier messages (yours and Ame's) are sent along with a new one.
const HISTORY_LIMIT: u32 = 20;
/// Context window in tokens. Raise it together with HISTORY_LIMIT.
const CONTEXT_TOKENS: u64 = 8192;
const DISCORD_LIMIT: usize = 2000;

struct Handler {
    ollama: Ollama,
    history: History,
    /// Answers one message at a time, so a quick follow-up sees the previous reply.
    turn: Mutex<()>,
}

impl Handler {
    async fn generate(
        &self,
        user_id: u64,
        text: &str,
    ) -> Result<String, Box<dyn Error + Send + Sync>> {
        let mut messages = vec![ChatMessage::system(SYSTEM_PROMPT.to_string())];
        messages.extend(self.history.recent(user_id, HISTORY_LIMIT)?);
        messages.push(ChatMessage::user(text.to_string()));

        let request = ChatMessageRequest::new(MODEL.to_string(), messages)
            .options(ModelOptions::default().num_ctx(CONTEXT_TOKENS));
        let response = self.ollama.send_chat_messages(request).await?;

        Ok(response.message.content)
    }
}

#[async_trait]
impl EventHandler for Handler {
    async fn message(&self, ctx: Context, msg: Message) {
        // Direct messages from people only, and only ones that contain text.
        if msg.author.bot || msg.guild_id.is_some() || msg.content.trim().is_empty() {
            return;
        }

        let _turn = self.turn.lock().await;
        let _typing = msg.channel_id.start_typing(&ctx.http);
        let user_id = msg.author.id.get();

        let reply = match self.generate(user_id, &msg.content).await {
            Ok(reply) => reply,
            Err(why) => {
                println!("Error generating reply: {why}");
                let notice = "(I couldn't come up with a reply. Check the bot logs.)";
                if let Err(why) = msg.channel_id.say(&ctx.http, notice).await {
                    println!("Error sending message: {why:?}");
                }
                return;
            }
        };

        for part in split_message(&reply, DISCORD_LIMIT) {
            if let Err(why) = msg.channel_id.say(&ctx.http, part).await {
                println!("Error sending message: {why:?}");
                return;
            }
        }

        if let Err(why) = self.history.add_exchange(user_id, &msg.content, &reply) {
            println!("Error saving history: {why}");
        }
    }

    async fn ready(&self, _: Context, ready: Ready) {
        println!("{} is connected!", ready.user.name);
    }
}

#[tokio::main]
async fn main() {
    let token = env::var("DISCORD_TOKEN").expect("Expected a token in the environment");
    let db_path = env::var("DB_PATH").unwrap_or_else(|_| "/data/ame.db".to_string());

    let handler = Handler {
        ollama: Ollama::new("http://ollama-vulkan".to_string(), 11434),
        history: History::open(&db_path).expect("Could not open the history database"),
        turn: Mutex::new(()),
    };

    // Message content is always included in direct messages, so no privileged intent is needed.
    let mut client = Client::builder(&token, GatewayIntents::DIRECT_MESSAGES)
        .event_handler(handler)
        .await
        .expect("Err creating client");

    if let Err(why) = client.start().await {
        println!("Client error: {why:?}");
    }
}
