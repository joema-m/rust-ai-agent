use anyhow::Ok;
use rust_ai_agent::{constant::DEEPSEEK_FLASH_V41, llm::structured::chat_complete_structured};
use tracing::Level;
use tracing_subscriber::FmtSubscriber;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv()?;

    let subscriber = FmtSubscriber::builder()
        .with_max_level(Level::INFO)
        .finish();
    tracing::subscriber::set_global_default(subscriber)?;

    let plan =
        chat_complete_structured(DEEPSEEK_FLASH_V41, Some("你是一个ai助手"), "介绍rag技术").await?;

    println!("Response: {plan:#?}");
    Ok(())
}
