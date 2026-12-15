use std::path::Path;
use std::sync::Arc;

use crate::api_client::ApiClient;
use crate::auth::{TokenData, TokenStore};
use crate::catalog::CharacterCatalog;

pub async fn login(
    api_client: &Arc<ApiClient>,
    token_store: &Arc<TokenStore>,
    email: &str,
    password: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    tracing::info!("Logging in as {}", email);

    let resp = api_client.login(email, password).await?;

    let token_data = TokenData {
        access_token: resp.access_token,
        refresh_token: resp.refresh_token,
        expires_in: resp.expires_in,
        user_id: resp.user.id,
        email: resp.user.email,
        role: resp.user.role,
    };

    token_store.save(&token_data)?;

    tracing::info!("Login successful");
    println!("Logged in as {} ({})", token_data.email, token_data.role);
    println!("Access token expires in {} seconds", token_data.expires_in);

    Ok(())
}

pub async fn logout(
    api_client: &Arc<ApiClient>,
    token_store: &Arc<TokenStore>,
) -> Result<(), Box<dyn std::error::Error>> {
    if let Ok(token) = require_token(token_store) {
        if let Err(e) = api_client
            .logout(&token.access_token, &token.refresh_token)
            .await
        {
            tracing::warn!("Server logout failed: {}", e);
        }
    }
    token_store.clear()?;
    tracing::info!("Logged out");
    println!("Logged out. Tokens cleared.");
    Ok(())
}

pub async fn whoami(
    api_client: &Arc<ApiClient>,
    token_store: &Arc<TokenStore>,
) -> Result<(), Box<dyn std::error::Error>> {
    let token = require_token(token_store)?;

    let chars = api_client
        .list_characters(&token.access_token, 1, 1, None)
        .await?;

    println!("Authenticated as:");
    println!("  User ID: {}", token.user_id);
    println!("  Email:   {}", token.email);
    println!("  Role:    {}", token.role);
    println!("  Total characters in database: {}", chars.total);

    Ok(())
}

pub async fn sync_character(
    api_client: &Arc<ApiClient>,
    token_store: &Arc<TokenStore>,
    id: &str,
    skip_releases: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let token = require_token(token_store)?;

    tracing::info!("Syncing character with SuperheroAPI ID: {}", id);
    println!("Syncing character ID {} from SuperheroAPI...", id);

    let character = api_client
        .sync_by_id(&token.access_token, id, skip_releases)
        .await?;

    println!("\n=== Synced Character ===");
    print_character(&character);

    Ok(())
}

pub async fn search_and_sync(
    api_client: &Arc<ApiClient>,
    token_store: &Arc<TokenStore>,
    query: &str,
    skip_releases: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let token = require_token(token_store)?;

    tracing::info!("Searching and syncing characters matching: {}", query);
    println!(
        "Searching SuperheroAPI for \"{}\" and syncing results...",
        query
    );

    let characters = api_client
        .search_and_sync(&token.access_token, query, skip_releases)
        .await?;

    println!("\n=== Synced {} character(s) ===\n", characters.len());
    for character in &characters {
        print_character(character);
        println!();
    }

    Ok(())
}

pub async fn list_characters(
    api_client: &Arc<ApiClient>,
    token_store: &Arc<TokenStore>,
    page: u64,
    limit: u64,
    search: &Option<String>,
) -> Result<(), Box<dyn std::error::Error>> {
    let token = require_token(token_store)?;

    let result = api_client
        .list_characters(&token.access_token, page, limit, search.as_deref())
        .await?;

    println!(
        "Characters (page {} of {}, {}/{} shown):",
        result.page,
        result.total.div_ceil(result.limit),
        result.data.len(),
        result.limit
    );
    println!();

    for character in &result.data {
        println!(
            "  {} ({}) [{}] - {} powers, {} appearances",
            character.alias,
            character.real_name,
            character.alignment,
            character.powers.len(),
            character.appearances_count
        );
    }

    if result.data.is_empty() {
        println!("  (no characters found)");
    }

    Ok(())
}

pub async fn sync_all_from_catalog(
    api_client: &Arc<ApiClient>,
    token_store: &Arc<TokenStore>,
    catalog_path: &Path,
    limit: usize,
    delay_seconds: u64,
    skip_releases: bool,
) -> Result<(), Box<dyn std::error::Error>> {
    let token = require_token(token_store)?;

    let catalog = if catalog_path.exists() {
        tracing::info!("Loading catalog from {}", catalog_path.display());
        CharacterCatalog::load(catalog_path)?
    } else {
        tracing::info!("Catalog file not found, using built-in catalog");
        CharacterCatalog::from_embedded()?
    };

    let characters = catalog.marvel_characters();
    let total = if limit == 0 {
        characters.len()
    } else {
        characters.len().min(limit)
    };

    println!(
        "Syncing {} Marvel character(s) from catalog (delay: {}s between requests)...",
        total, delay_seconds
    );
    println!();

    let mut success = 0;
    let mut failed = 0;

    for (i, entry) in characters.iter().enumerate() {
        if limit > 0 && i >= limit {
            break;
        }

        tracing::info!("Syncing {} (ID: {})", entry.name, entry.id);
        print!(
            "[{}/{}] Syncing {} (ID: {})... ",
            i + 1,
            total,
            entry.name,
            entry.id
        );

        match api_client
            .sync_by_id(&token.access_token, &entry.id, skip_releases)
            .await
        {
            Ok(character) => {
                println!(
                    "OK (alias: {}, powers: {}{})",
                    character.alias,
                    character.powers.len(),
                    character
                        .releases
                        .as_ref()
                        .map(|r| format!(", releases tagged: {}", r.tagged))
                        .unwrap_or_default()
                );
                success += 1;
            }
            Err(e) => {
                println!("FAILED: {}", e);
                failed += 1;
            }
        }

        if delay_seconds > 0 && i + 1 < total {
            tokio::time::sleep(std::time::Duration::from_secs(delay_seconds)).await;
        }
    }

    println!();
    println!("=== Sync Complete ===");
    println!("  Total:   {}", total);
    println!("  Success: {}", success);
    println!("  Failed:  {}", failed);

    Ok(())
}

fn require_token(token_store: &Arc<TokenStore>) -> Result<TokenData, Box<dyn std::error::Error>> {
    Ok(token_store
        .load()
        .ok_or_else(|| "Not authenticated. Run 'marvel-cli login' first.".to_string())?)
}

fn print_character(character: &crate::api_client::CharacterResponse) {
    println!("ID:          {}", character.id);
    println!("Alias:       {}", character.alias);
    println!("Real Name:   {}", character.real_name);
    println!("Alignment:   {}", character.alignment);
    println!("Status:      {}", character.status);
    println!("Powers:      {}", character.powers.len());
    for power in &character.powers {
        println!("  - {} ({})", power.name, power.category);
    }
    println!("Appearances: {}", character.appearances_count);
    println!("Created:     {}", character.created_at);
    println!("Updated:     {}", character.updated_at);
    if let Some(releases) = &character.releases {
        println!("{}", release_line(releases));
    }
    if let Some(desc) = &character.description {
        if desc.len() > 200 {
            println!("Description: {}...", &desc[..200]);
        } else {
            println!("Description: {}", desc);
        }
    }
}

pub fn release_line(releases: &crate::api_client::ReleaseTagSummary) -> String {
    let mut line = format!(
        "Releases:    {} tagged ({} new, {} reused, {} OMDb call(s))",
        releases.tagged, releases.created, releases.reused, releases.omdb_calls
    );
    if releases.failed {
        line.push_str(" - release lookup failed, character saved");
    }
    if let Some(message) = &releases.message {
        line.push_str(&format!("\n             note: {}", message));
    }
    line
}
