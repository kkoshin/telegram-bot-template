use std::env;

use fluent_i18n::{set_locale, t};
use teloxide::{
    dispatching::dialogue::GetChatId, prelude::*, types::MessageKind, utils::command::BotCommands,
};

#[derive(BotCommands, Clone)]
#[command(rename_rule = "lowercase")]
enum Command {
    #[command(description = "start")]
    Start,

    #[command(description = "bot version")]
    Version,
}

fn refresh_current_locale(msg: &Message) -> String {
    let lang = msg
        .from
        .as_ref()
        .and_then(|user| user.language_code.clone())
        .unwrap_or_else(|| "en".to_string());

    if lang == "zh-hans" {
        // 指向这个简体中文
        set_locale(Some("zh-CN")).unwrap();
    } else {
        set_locale(Some(lang.as_str())).unwrap();
    }
    lang
}

pub(crate) async fn answer_message(bot: Bot, update: Update, msg: Message) -> ResponseResult<()> {
    refresh_current_locale(&msg);
    let bot_name = env::var("BOT_NAME").unwrap_or_else(|_| "your_bot_name".to_string());
    if let MessageKind::Common(_) = &msg.kind {
        if let Some(text) = msg.text() {
            if let Ok(cmd) = Command::parse(text, &bot_name) {
                handle_command(&bot, msg, cmd).await?;
            }
        }
    }
    Ok(())
}

async fn handle_command(bot: &Bot, msg: Message, cmd: Command) -> ResponseResult<()> {
    match cmd {
        Command::Start => {
            answer_welcome_msg(bot, msg.chat_id().unwrap()).await?;
        }
        Command::Version => {
            let package_name = env!("CARGO_PKG_NAME");
            let version = env!("CARGO_PKG_VERSION");
            bot.send_message(
                msg.chat_id().unwrap(),
                format!(
                    "{}: v{} ({} {})",
                    package_name,
                    version,
                    env!("VERGEN_GIT_SHA"),
                    env!("VERGEN_BUILD_DATE"),
                ),
            )
            .await?;
        }
    }
    Ok(())
}

async fn answer_welcome_msg(bot: &Bot, chat_id: ChatId) -> ResponseResult<()> {
    bot.send_message(chat_id, t!("welcome")).await?;
    Ok(())
}
