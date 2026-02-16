use teloxide::prelude::*;
use url::Url;

// 这个文件是一个独立的程序，专门用来设置 Webhook
#[tokio::main]
async fn main() {
    // 初始化环境变量和日志
    dotenvy::dotenv().ok();
    pretty_env_logger::init();

    log::info!("Starting deployment process: setting webhook...");

    // 从环境变量创建 Bot 实例
    let bot = Bot::from_env();

    // 从环境变量读取 Webhook URL
    let url = match std::env::var("BOT_WEBHOOK_URL") {
        Ok(url) => url,
        Err(_) => {
            log::error!("BOT_WEBHOOK_URL environment variable not set!");
            std::process::exit(1); // 失败退出
        }
    };

    log::info!("Setting webhook to URL: {}", url);

    // 解析 URL
    let u = match Url::parse(url.as_str()) {
        Ok(u) => u,
        Err(e) => {
            log::error!("Failed to parse BOT_WEBHOOK_URL: {}", e);
            std::process::exit(1); // 失败退出
        }
    };

    // 调用 Teloxide API 设置 Webhook
    match bot.set_webhook(u).await {
        Ok(_) => log::info!("Webhook set successfully!"),
        Err(e) => {
            log::error!("Failed to set webhook: {}", e);
            std::process::exit(1); // 失败退出
        }
    }

    log::info!("Deployment script finished successfully.");
}
