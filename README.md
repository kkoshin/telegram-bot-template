# Introduction
## Prerequisites

- [Rust](https://www.rust-lang.org/tools/install)
- [Cargo Lambda](https://www.cargo-lambda.info/guide/installation.html)

## Building
Package the project into a Zip file, and then deploy the code manually.

```bash
cargo lambda build --release --output-format zip
```

## Deploying

When setting up the runtime, remember to select `Amazon Linux 2023` on the x86_64 architecture. The handler should be `bootstrap`.

Associate the AWS Lambda function URL with the bot's webhook.
```bash
cargo run --bin deploy
```

## Env
You can create a `.env` file in the project directory to set the required environment variables.

See `.env.example` for reference.

- `TELOXIDE_TOKEN`: The bot's token.
- `BOT_WEBHOOK_URL`: The URL used to set the bot's webhook.

## Locales
Update the contents of `strings.csv`, then run the following command to refresh the localization strings.

```bash
cargo run --example generate_ftl
```

## Verification
If everything is working correctly, sending `/version` to the bot will yield a reply similar to the following:

```
telegram-bot: v0.1.0 (5a2c563 2025-11-05)
```
