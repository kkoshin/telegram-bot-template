use teloxide::{
    prelude::{Requester, ResponseResult},
    types::CallbackQuery,
    Bot,
};

pub(crate) async fn handle_data_callback_query(
    bot: Bot,
    query: CallbackQuery,
) -> ResponseResult<()> {
    bot.answer_callback_query(query.id).await?;
    Ok(())
}
