#[cfg(not(debug_assertions))]
use {
    http_handler::function_handler,
    lambda_http::{run, service_fn, tracing, Error},
};
#[cfg(not(debug_assertions))]
mod http_handler;

#[cfg(not(debug_assertions))]
#[tokio::main]
async fn main() -> Result<(), Error> {
    dotenvy::dotenv().ok();
    pretty_env_logger::init();
    tracing::init_default_subscriber();

    run(service_fn(function_handler)).await
}

#[cfg(debug_assertions)]
use {
    crate::bot_handler::bot_event_handler::handle_data_callback_query,
    crate::bot_handler::bot_message_handler::answer_message, dotenvy, log, pretty_env_logger,
    teloxide::prelude::*,
};

mod bot_handler;
use fluent_i18n::i18n;

i18n!("locales");

#[cfg(debug_assertions)]
#[tokio::main]
async fn main() {
    run_local_polling().await
}

#[cfg(debug_assertions)]
async fn run_local_polling() {
    dotenvy::dotenv().ok();
    pretty_env_logger::init();
    log::info!("Starting bot in DEBUG mode (local REPL)...");

    let bot = Bot::from_env();
    Dispatcher::builder(
        bot,
        dptree::entry()
            .branch(Update::filter_message().endpoint(answer_message))
            .branch(Update::filter_callback_query().endpoint(handle_data_callback_query)),
    )
    .enable_ctrlc_handler()
    .build()
    .dispatch()
    .await;
}
