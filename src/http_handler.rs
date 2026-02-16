use crate::bot_handler::bot_event_handler::handle_data_callback_query;
use crate::bot_handler::bot_message_handler::answer_message;
use lambda_http::{Body, Error, Request, Response};
use teloxide::prelude::*;
use teloxide::types::{Update, UpdateKind};

pub(crate) async fn function_handler(event: Request) -> Result<Response<Body>, Error> {
    let bot = Bot::from_env();
    // Parse the update from the request body
    let update: Update = serde_json::from_slice(event.body().as_ref())?;

    log::info!("process message：{:?}", update);
    // Process the update
    dispatch_message(update, bot).await?;

    // Return a 200 OK response to Telegram
    Ok(Response::builder()
        .status(200)
        .header("Content-Type", "application/json")
        .body(Body::Empty)?)
}

async fn dispatch_message(update: Update, bot: Bot) -> ResponseResult<()> {
    match &update.kind.clone() {
        UpdateKind::Message(ref msg) => {
            if let Err(e) = answer_message(bot, update, msg.clone()).await {
                // Log the error, but still return 200 OK to Telegram to avoid retries
                log::error!("Error processing message: {:?}", e);
            }
        }
        UpdateKind::CallbackQuery(ref query) => {
            handle_data_callback_query(bot, query.clone()).await?
        }
        _ => {}
    }
    Ok(())
}
