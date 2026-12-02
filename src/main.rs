use anyhow::Result;
use steam_vent::auth::{FileGuardDataStore, UserProvidedAuthConfirmationHandler};
use steam_vent::{Connection, GenericGCHandshake, ServerList};
use tracing::info;

fn read_account() -> Result<(String, String)> {
    let username = dotenvy::var("STEAM_USERNAME")?;
    let password = dotenvy::var("STEAM_PASSWORD")?;

    Ok((username, password))
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_env_filter("info,steam_vent=warn")
        .with_target(false)
        .init();

    let (username, password) = read_account()?;

    let servers = ServerList::discover().await?;
    let guard = FileGuardDataStore::user_cache();
    let confirm = UserProvidedAuthConfirmationHandler::new(tokio::io::stdin(), tokio::io::sink());

    let connection = Connection::login(&servers, &username, &password, guard, confirm).await?;

    let steam_id = connection.steam_id().steam64();
    info!("logged in: https://steamcommunity.com/profiles/{steam_id}");

    let handshake = GenericGCHandshake::new(1422450);
    let (_gc, _welcome) = connection.game_coordinator(&handshake).await?;

    tokio::signal::ctrl_c().await?;
    Ok(())
}
