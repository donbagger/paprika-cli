# Paprika CLI — Comprehensive Build Plan

**Purpose:** This document is a self-contained specification for building the `paprika` CLI tool from scratch. It covers everything: API references, architectural decisions, command design, file structure, and implementation phases. Feed this entire document to a Claude Code agent session and it should be able to build the project without any additional context.

**Target:** A Rust CLI tool (binary name: `paprika`) that provides human-friendly terminal access to both CoinPaprika and DexPaprika APIs, modeled after the Polymarket CLI architecture.

**Origin:** This CLI was requested by the CoinPaprika/DexPaprika team lead, who specifically recommended the Polymarket CLI as the reference architecture. The lead requires `npx` integration as a priority distribution method.

---

## CRITICAL: Zero-assumption methodology

**DO NOT assume or hallucinate any API response structure.** Before implementing any response type (`struct`), you MUST:

1. **Call the actual API endpoint** using `curl` or `reqwest` and capture the real JSON response
2. **Base your serde struct fields on the actual response** — not on this document's descriptions, not on guesses
3. **Test every command** against the live API before marking it complete
4. **Handle missing/null fields gracefully** — use `Option<T>` for any field that might not always be present

The API descriptions in this document are guidelines. The live API is the source of truth. If the live response has different field names or structure than what's documented here, **trust the live response**.

**Test URLs to verify before coding:**
```bash
# CoinPaprika — all free, no auth needed
curl -s https://api.coinpaprika.com/v1/global | jq '.' | head -20
curl -s https://api.coinpaprika.com/v1/coins | jq '.[0]'
curl -s https://api.coinpaprika.com/v1/tickers/btc-bitcoin | jq '.'
curl -s https://api.coinpaprika.com/v1/coins/btc-bitcoin | jq '. | keys'
curl -s https://api.coinpaprika.com/v1/tags | jq '.[0]'
curl -s https://api.coinpaprika.com/v1/exchanges | jq '.[0]'
curl -s "https://api.coinpaprika.com/v1/search?q=bitcoin&limit=2" | jq '.'
curl -s "https://api.coinpaprika.com/v1/price-converter?base_currency_id=btc-bitcoin&quote_currency_id=eth-ethereum&amount=1" | jq '.'
curl -s https://api.coinpaprika.com/v1/coins/btc-bitcoin/ohlcv/today | jq '.'
curl -s https://api.coinpaprika.com/v1/coins/btc-bitcoin/ohlcv/latest | jq '.'
curl -s https://api.coinpaprika.com/v1/coins/btc-bitcoin/events | jq '.[0]'
curl -s https://api.coinpaprika.com/v1/coins/btc-bitcoin/exchanges | jq '.[0]'
curl -s "https://api.coinpaprika.com/v1/coins/btc-bitcoin/markets?quotes=USD" | jq '.[0]'
curl -s https://api.coinpaprika.com/v1/exchanges/binance | jq '. | keys'
curl -s "https://api.coinpaprika.com/v1/exchanges/binance/markets?quotes=USD" | jq '.[0]'
curl -s https://api.coinpaprika.com/v1/contracts | jq '.[0:3]'
curl -s https://api.coinpaprika.com/v1/contracts/eth-ethereum | jq '.[0]'
curl -s https://api.coinpaprika.com/v1/contracts/eth-ethereum/0xdac17f958d2ee523a2206206994597c13d831ec7 | jq '. | keys'
curl -s https://api.coinpaprika.com/v1/people/vitalik-buterin | jq '. | keys'
curl -s https://api.coinpaprika.com/v1/tags/cryptocurrency | jq '.'

# DexPaprika — all free, no auth needed
curl -s https://api.dexpaprika.com/networks | jq '.[0]'
curl -s https://api.dexpaprika.com/networks/ethereum/dexes | jq '.[0]'
curl -s "https://api.dexpaprika.com/networks/ethereum/pools?limit=2" | jq '.[0]'
curl -s https://api.dexpaprika.com/networks/ethereum/pools/0x88e6a0c2ddd26feeb64f039a2c41296fcb3f5640 | jq '. | keys'
curl -s "https://api.dexpaprika.com/networks/ethereum/pools/0x88e6a0c2ddd26feeb64f039a2c41296fcb3f5640/transactions?limit=2" | jq '.[0]'
curl -s "https://api.dexpaprika.com/networks/ethereum/pools/0x88e6a0c2ddd26feeb64f039a2c41296fcb3f5640/ohlcv?start=2025-01-01&limit=2" | jq '.[0]'
curl -s https://api.dexpaprika.com/networks/ethereum/tokens/0xc02aaa39b223fe8d0a0e5c4f27ead9083c756cc2 | jq '. | keys'
curl -s "https://api.dexpaprika.com/networks/ethereum/tokens/0xc02aaa39b223fe8d0a0e5c4f27ead9083c756cc2/pools?limit=2" | jq '.[0]'
curl -s "https://api.dexpaprika.com/search?query=uniswap" | jq '. | keys'
curl -s https://api.dexpaprika.com/stats | jq '.'
curl -s "https://api.dexpaprika.com/networks/ethereum/multi/prices?tokens=0xc02aaa39b223fe8d0a0e5c4f27ead9083c756cc2,0xdac17f958d2ee523a2206206994597c13d831ec7" | jq '.'
```

**Run ALL of these curls at the start of your session, capture the outputs, and use them to build your serde structs.**

---

## Table of contents

1. [Project overview](#1-project-overview)
2. [Reference architecture: Polymarket CLI](#2-reference-architecture-polymarket-cli)
3. [CoinPaprika API reference](#3-coinpaprika-api-reference)
4. [DexPaprika API reference](#4-dexpaprika-api-reference)
5. [Verified API response samples](#5-verified-api-response-samples)
6. [Free vs paid endpoints](#6-free-vs-paid-endpoints)
7. [Command design — COMPLETE REFERENCE (48 commands)](#7-command-design--complete-reference-48-commands)
8. [AI-agent friendliness and attribution](#8-ai-agent-friendliness-and-attribution)
9. [File structure](#9-file-structure)
10. [Implementation details](#10-implementation-details)
11. [Output formatting](#11-output-formatting)
12. [Configuration and authentication](#12-configuration-and-authentication)
13. [Error handling](#13-error-handling)
14. [Testing strategy](#14-testing-strategy)
15. [Distribution](#15-distribution)
16. [Implementation phases](#16-implementation-phases)
17. [DexPaprika SSE streaming](#17-dexpaprika-sse-streaming)
18. [Future: MCP mode](#18-future-mcp-mode)
19. [Existing MCP servers reference](#19-existing-mcp-servers-reference)

**Appendices:** A (CoinPaprika ID format), B (DexPaprika network IDs), C (Existing MCP servers), D (Polymarket CLI reference)

---

## 1. Project overview

### What we're building

A Rust CLI called `paprika` that wraps both the CoinPaprika API (centralized exchange data, coin info, tickers, OHLCV) and the DexPaprika API (DEX data, pools, tokens, on-chain trading activity). Users run commands like:

```bash
paprika coins list --limit 10
paprika coin btc-bitcoin
paprika ticker btc-bitcoin
paprika dex networks
paprika dex pools ethereum --limit 5
paprika search "bitcoin"
```

### Design principles

1. **Two output modes everywhere:** `--output table` (default, human-readable) and `--output json` (machine-readable, for scripts/agents)
2. **No wallet/auth required for most commands.** CoinPaprika API key is optional (free tier works without it). DexPaprika is fully free, no auth.
3. **Modeled after Polymarket CLI architecture:** `commands/` module for logic, `output/` module for rendering, clap derive for CLI parsing, anyhow for errors.
4. **Installable via cargo, Homebrew, and a shell script.** Future: npm wrapper for `npx paprika`.

### Key decisions already made

- **Language:** Rust (matches Polymarket CLI reference, fast binaries, cross-platform)
- **CLI framework:** clap 4 with derive macros
- **Async runtime:** tokio
- **HTTP client:** reqwest (with rustls for TLS)
- **Table rendering:** tabled 0.17
- **Error handling:** anyhow
- **JSON:** serde + serde_json
- **Binary name:** `paprika`
- **Crate name:** `paprika-cli`

---

## 2. Reference architecture: Polymarket CLI

The Polymarket CLI (cloned at `reference-polymarket-cli/` in this directory) is our architectural template. Here's the pattern to replicate:

### Entry point pattern (`src/main.rs`)

```rust
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(name = "paprika", about = "CoinPaprika & DexPaprika CLI", version)]
pub(crate) struct Cli {
    #[command(subcommand)]
    command: Commands,

    /// Output format: table or json
    #[arg(short, long, global = true, default_value = "table")]
    pub(crate) output: OutputFormat,

    /// CoinPaprika API key (overrides env var and config file)
    #[arg(long, global = true)]
    api_key: Option<String>,
}

#[derive(Subcommand)]
enum Commands {
    // ... subcommands listed here
}

#[tokio::main]
async fn main() -> ExitCode {
    let cli = Cli::parse();
    let output = cli.output;

    if let Err(e) = run(cli).await {
        match output {
            OutputFormat::Json => {
                println!("{}", serde_json::json!({"error": e.to_string()}));
            }
            OutputFormat::Table => {
                eprintln!("Error: {e}");
            }
        }
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
```

### Commands module pattern (`src/commands/markets.rs` example)

Each command group follows this pattern:
1. Define an `Args` struct with `#[derive(Args)]` containing a `#[command(subcommand)]`
2. Define a `Command` enum with `#[derive(Subcommand)]` listing sub-actions (List, Get, Search, etc.)
3. Each variant has its own CLI arguments as struct fields
4. An `execute()` async function matches on the command and calls the API
5. The execute function takes the API client, args, and output format
6. Every match arm has two branches: `OutputFormat::Table` calls a print function, `OutputFormat::Json` calls `print_json()`

### Output module pattern (`src/output/markets.rs` example)

Each output module:
1. Defines a `Row` struct with `#[derive(Tabled)]` for table display
2. Has a conversion function that maps API response to Row (handling missing fields with `"—"`)
3. Has a `print_*_table()` function that creates a `Table::new(rows).with(Style::rounded())`
4. Has a `print_*_detail()` function using `detail_field!` macro for single-item views
5. Uses helper functions: `truncate(s, max)`, `format_decimal(n)`, `print_json(data)`, `print_detail_table(rows)`

### Config pattern (`src/config.rs`)

Three-tier priority: CLI flag > environment variable > config file.

Config file at `~/.config/paprika/config.json`:
```json
{
  "api_key": "your-key-here"
}
```

### Shell / REPL pattern (`src/shell.rs`)

Interactive mode using rustyline:
- Prompt: `paprika> `
- Prepends "paprika" to user input and re-parses with clap
- Supports command history
- Handles Ctrl+C (continue) and Ctrl+D (exit)

---

## 3. CoinPaprika API reference

**Base URL (free):** `https://api.coinpaprika.com/v1`
**Base URL (paid):** `https://api-pro.coinpaprika.com/v1`

**Authentication:** Optional. If API key is provided, send as `Authorization` header. Two schemes:
- Raw (default): `Authorization: <api-key>`
- Bearer: `Authorization: Bearer <api-key>`

**Rate limits:** 10 requests/second per IP. Free plan: 20,000 requests/month.

**Coin ID format:** `{symbol}-{name}` in lowercase, e.g., `btc-bitcoin`, `eth-ethereum`, `usdt-tether`

### Endpoints to implement

#### GET /global
- Returns: `market_cap_usd`, `volume_24h_usd`, `cryptocurrencies_number`, `bitcoin_dominance_percentage`, `ath_value`, `ath_date`
- No parameters
- CLI: `paprika global`

#### GET /coins
- Returns array of: `id`, `name`, `symbol`, `rank`, `is_active`, `type`, `is_new`
- Free plan limited to 2,000 coins
- CLI: `paprika coins list [--limit N]`

#### GET /coins/{coin_id}
- Returns: `id`, `name`, `symbol`, `rank`, `is_active`, `type`, `description`, `open_source`, `started_at`, `development_status`, `proof_type`, `org_structure`, `hash_algorithm`, `tags`, `team`, `links`, `whitepaper`
- CLI: `paprika coin <coin_id>`

#### GET /coins/{coin_id}/events
- Returns array of events for the coin
- CLI: `paprika coin-events <coin_id> [--limit N]`

#### GET /coins/{coin_id}/exchanges
- Returns array of exchanges where coin is traded
- CLI: `paprika coin-exchanges <coin_id> [--limit N]`

#### GET /coins/{coin_id}/markets
- Query params: `quotes` (e.g., "USD,BTC")
- Returns array of markets for the coin
- CLI: `paprika coin-markets <coin_id> [--quotes USD,BTC]`

#### GET /tickers
- Query params: `quotes` (default "USD"), `limit`
- Returns array of: `id`, `name`, `symbol`, `rank`, `circulating_supply`, `total_supply`, `max_supply`, `beta_value`, `quotes.USD.price`, `quotes.USD.volume_24h`, `quotes.USD.market_cap`, `quotes.USD.percent_change_1h`, `quotes.USD.percent_change_24h`, `quotes.USD.percent_change_7d`, `quotes.USD.ath_price`
- CLI: `paprika tickers [--limit N] [--quotes USD,BTC]`

#### GET /tickers/{coin_id}
- Query params: `quotes`
- Returns: same as above for single coin
- CLI: `paprika ticker <coin_id> [--quotes USD]`

#### GET /tickers/{coin_id}/historical
- Query params: `start` (required, ISO date), `end`, `interval` (5m|10m|15m|30m|45m|1h|2h|3h|6h|12h|24h|1d|7d|14d|30d|90d|365d), `quote`, `limit`
- Returns array of: `timestamp`, `price`, `volume_24h`, `market_cap`
- CLI: `paprika ticker-history <coin_id> --start 2024-01-01 [--end ...] [--interval 24h] [--limit 50]`

#### GET /coins/{coin_id}/ohlcv/latest
- Query params: `quote` (default "usd")
- Returns: `time_open`, `time_close`, `open`, `high`, `low`, `close`, `volume`, `market_cap`
- CLI: `paprika ohlcv-latest <coin_id>`

#### GET /coins/{coin_id}/ohlcv/today
- Query params: `quote`
- Returns: same as above (incomplete day)
- CLI: `paprika ohlcv-today <coin_id>`

#### GET /coins/{coin_id}/ohlcv/historical
- Query params: `start` (required), `end`, `interval` (5m|15m|30m|1h|6h|12h|24h), `quote`, `limit`
- Returns array of OHLCV data
- CLI: `paprika ohlcv <coin_id> --start 2024-01-01 [--end ...] [--interval 24h] [--limit 50]`

#### GET /exchanges
- Query params: `quotes`, `limit`
- Returns array of: `id`, `name`, `active`, `currencies`, `markets`, `volume` etc.
- CLI: `paprika exchanges [--limit N] [--quotes USD]`

#### GET /exchanges/{exchange_id}
- Query params: `quotes`
- Returns: exchange details
- CLI: `paprika exchange <exchange_id>`

#### GET /exchanges/{exchange_id}/markets
- Query params: `quotes`, `limit`
- Returns: markets on the exchange
- CLI: `paprika exchange-markets <exchange_id> [--limit N]`

#### GET /tags
- Query params: `additional_fields`, `limit`
- Returns: `id`, `name`, `description`, `type`, `coin_counter`, `ico_counter`
- CLI: `paprika tags [--limit N]`

#### GET /tags/{tag_id}
- Query params: `additional_fields`
- Returns: tag detail
- CLI: `paprika tag <tag_id>`

#### GET /people/{person_id}
- Returns: person details, positions, social links
- CLI: `paprika person <person_id>`

#### GET /search
- Query params: `q` (required), `categories` (currencies,exchanges,icos,people,tags), `limit`, `modifier`
- Returns: matching results across categories
- CLI: `paprika search <query> [--categories currencies,exchanges] [--limit N]`

#### GET /price-converter
- Query params: `base_currency_id` (required), `quote_currency_id` (required), `amount` (default 1)
- Returns: converted price
- CLI: `paprika convert <base> <quote> [--amount N]`

#### GET /contracts
- Returns: list of contract platforms
- CLI: `paprika platforms`

#### GET /contracts/{platform_id}
- Returns: contracts on a platform
- CLI: `paprika contracts <platform_id> [--limit N]`

#### GET /contracts/{platform_id}/{contract_address}
- Returns: ticker data for contract
- CLI: `paprika contract-ticker <platform_id> <contract_address>`

#### GET /contracts/{platform_id}/{contract_address}/historical
- Query params: `start` (required), `end`, `interval`, `limit`
- Returns: historical ticker data for a contract address
- **PAID** (Starter+ plan) — returns 402 without key
- CLI: `paprika contract-history <platform_id> <contract_address> --start 2024-01-01 [--end ...] [--interval 24h] [--limit N]`

#### GET /key/info
- Returns: plan info, usage stats
- **PAID** — requires API key to be set
- CLI: `paprika key-info`

#### GET /coins/mappings
- Returns: ID mappings between CoinPaprika and other platforms (CoinGecko, CoinMarketCap, CryptoCompare, DTI, ISIN)
- **PAID** (Business+ plan) — returns 402 without Business key
- CLI: `paprika mappings`

#### GET /changelog/ids
- Query params: `page` (default 1), `limit` (default 50)
- Returns: changelog of coin ID changes
- **PAID** (Starter+ plan) — returns 402 without key
- CLI: `paprika changelog [--limit N] [--page N]`

---

## 4. DexPaprika API reference

**Base URL:** `https://api.dexpaprika.com`

**Authentication:** None required. Completely free, no API key needed.

**No rate limits currently enforced** (fair usage expected).

### Endpoints to implement

All DexPaprika commands should be grouped under the `dex` subcommand.

#### GET /networks
- Returns array of: `id`, `display_name`, `name`, `dexes_count`, `chain`
- CLI: `paprika dex networks`

#### GET /networks/{network}/dexes
- Query params: `page` (default 0), `limit` (default 10)
- Returns array of: `id`, `name`, `protocol`, `pools_count`, `volume_usd`, `liquidity_usd`
- CLI: `paprika dex dexes <network> [--limit N] [--page N]`

#### GET /networks/{network}/pools
- Query params: `page`, `limit`, `order_by` (volume_usd|liquidity_usd|price_usd|transactions|last_price_change_usd_24h|created_at), `sort` (asc|desc)
- Returns array of pool objects
- CLI: `paprika dex pools <network> [--limit N] [--order-by volume_usd] [--sort desc]`

#### GET /networks/{network}/pools/{pool_address}
- Query params: `inversed` (bool)
- Returns: `id`, `dex_id`, `dex_name`, `tokens`, `price_usd`, `volume_usd`, `liquidity_usd`, `transactions`, `last_price_change_usd_24h`, `created_at`
- CLI: `paprika dex pool <network> <pool_address> [--inversed]`

#### GET /networks/{network}/dexes/{dex}/pools
- Query params: `page`, `limit`
- Returns: pools on a specific DEX
- CLI: `paprika dex dex-pools <network> <dex> [--limit N]`

#### GET /networks/{network}/pools/{pool_address}/transactions
- Query params: `page`, `limit` (max 100)
- Returns: array of transactions
- CLI: `paprika dex transactions <network> <pool_address> [--limit N]`

#### GET /networks/{network}/pools/{pool_address}/ohlcv
- Query params: `start` (required, unix timestamp or yyyy-mm-dd), `end`, `interval` (1m|5m|10m|15m|30m|1h|6h|12h|24h), `limit` (max 366), `inversed`
- Returns: array of `open`, `high`, `low`, `close`, `volume`
- CLI: `paprika dex pool-ohlcv <network> <pool_address> --start 2024-01-01 [--interval 24h] [--limit 50]`

#### GET /networks/{network}/tokens/{token_address}
- Returns: `id`, `name`, `symbol`, `chain`, `decimals`, `total_supply`, `summary` (with `price_usd`, `liquidity_usd`, and time-period stats for 24h, 6h, 1h, etc.)
- CLI: `paprika dex token <network> <token_address>`

#### GET /networks/{network}/tokens/{token_address}/pools
- Query params: `page`, `limit`, `sort`, `orderBy` (volume_usd|liquidity_usd|price_usd|transactions), `pairWith`
- Returns: pools containing this token
- CLI: `paprika dex token-pools <network> <token_address> [--limit N] [--order-by volume_usd]`

#### GET /networks/{network}/multi/prices
- Query params: `tokens` (required, comma-separated, max 10)
- Returns: array of `id`, `chain`, `price_usd`
- CLI: `paprika dex prices <network> --tokens <addr1,addr2,...>`

#### GET /search
- Query params: `query` (required)
- Returns: results in `tokens`, `pools`, `dexes` categories
- CLI: integrated into `paprika search` with `--dex` flag, or `paprika dex search <query>`

#### GET /stats
- Returns: `networks`, `dexes`, `pools`, `tokens` (counts)
- CLI: `paprika dex stats`

#### SSE streaming — `https://streaming.dexpaprika.com/stream`
- **GET** for single token: `?method=t_p&chain={chain}&address={address}`
- **POST** for multiple tokens (up to 2,000): JSON array body
- Returns: Server-Sent Events with `{a, c, p, t, t_p}` fields (~1 sec frequency)
- CLI: `paprika dex stream <network> <address>` / `paprika dex stream --tokens <file>`
- **Full specification: See Section 17**

---

## 5. Verified API response samples

These are REAL responses captured from live API calls on 2026-02-24. Use these as reference when building serde structs, but ALWAYS verify against a fresh curl before coding.

### CoinPaprika verified responses

#### GET /global — actual response
```json
{
  "market_cap_usd": 2313024615287,
  "volume_24h_usd": 137652942076,
  "bitcoin_dominance_percentage": 55.5,
  "cryptocurrencies_number": 12940,
  "market_cap_ath_value": 4823580636226,
  "market_cap_ath_date": "2025-10-05T10:10:00Z",
  "volume_24h_ath_value": 2461621335224,
  "volume_24h_ath_date": "2022-03-26T03:05:00Z",
  "volume_24h_percent_from_ath": -94.41,
  "volume_24h_percent_to_ath": 1688.28,
  "market_cap_change_24h": -0.51,
  "volume_24h_change_24h": -21.8,
  "last_updated": 1771976124
}
```

#### GET /coins — actual first item
```json
{
  "id": "btc-bitcoin",
  "name": "Bitcoin",
  "symbol": "BTC",
  "rank": 1,
  "is_new": false,
  "is_active": true,
  "type": "coin"
}
```

#### GET /tickers/btc-bitcoin — actual response
```json
{
  "id": "btc-bitcoin",
  "name": "Bitcoin",
  "symbol": "BTC",
  "rank": 1,
  "circulating_supply": 19994362,
  "total_supply": 19994362,
  "max_supply": 21000000,
  "beta_value": 0.915354,
  "first_data_at": "2010-07-17T00:00:00Z",
  "last_updated": "2026-02-24T23:35:28Z",
  "quotes": {
    "USD": {
      "price": 64176.57877967949,
      "volume_24h": 35860748312.905464,
      "volume_24h_change_24h": -23.64,
      "market_cap": 1283169748042,
      "market_cap_change_24h": -1.07,
      "percent_change_15m": 0.05,
      "percent_change_30m": 0.39,
      "percent_change_1h": 0.09,
      "percent_change_6h": -0.04,
      "percent_change_12h": 1.51,
      "percent_change_24h": -1.07,
      "percent_change_7d": -5.05,
      "percent_change_30d": -27.2,
      "percent_change_1y": -27.78,
      "ath_price": 126173.1777846797,
      "ath_date": "2025-10-06T19:00:40Z",
      "percent_from_price_ath": -49.13
    }
  }
}
```

#### GET /coins/btc-bitcoin — actual response (key fields)
```json
{
  "id": "btc-bitcoin",
  "name": "Bitcoin",
  "symbol": "BTC",
  "rank": 1,
  "is_new": false,
  "is_active": true,
  "type": "coin",
  "logo": "https://static.coinpaprika.com/coin/btc-bitcoin/logo.png",
  "tags": [
    {"id": "segwit", "name": "Segwit", "coin_counter": 12, "ico_counter": 0},
    {"id": "cryptocurrency", "name": "Cryptocurrency", "coin_counter": 1281, "ico_counter": 40}
  ],
  "team": [
    {"id": "satoshi-nakamoto", "name": "Satoshi Nakamoto", "position": "Founder"},
    {"id": "wladimir-j-van-der-laan", "name": "Wladimir J. van der Laan", "position": "Blockchain Developer"}
  ],
  "description": "Bitcoin (BTC) is a decentralized digital currency...",
  "message": "",
  "open_source": true,
  "started_at": "2009-01-03T00:00:00Z",
  "development_status": "Working product",
  "hardware_wallet": true,
  "proof_type": "Proof of Work",
  "org_structure": "Decentralized",
  "hash_algorithm": "SHA256",
  "links": {
    "explorer": ["https://blockchair.com/bitcoin/?from=coinpaprika"],
    "facebook": ["https://www.facebook.com/bitcoins/"],
    "reddit": ["https://www.reddit.com/r/bitcoin"],
    "source_code": ["https://github.com/bitcoin/bitcoin"],
    "website": ["https://bitcoin.org/"],
    "youtube": ["https://www.youtube.com/watch?v=Gc2en3nHxA4&"]
  },
  "links_extended": [
    {"url": "https://github.com/bitcoin/bitcoin", "type": "source_code", "stats": {"contributors": 1205, "stars": 78841}},
    {"url": "https://www.reddit.com/r/bitcoin", "type": "reddit", "stats": {"subscribers": 5958815}}
  ],
  "whitepaper": {
    "link": "https://static.coinpaprika.com/storage/cdn/whitepapers/215.pdf",
    "thumbnail": "https://static.coinpaprika.com/storage/cdn/whitepapers/217.jpg"
  },
  "first_data_at": "2010-07-17T00:00:00Z",
  "last_data_at": "2026-02-24T23:37:00Z"
}
```

#### GET /coins/btc-bitcoin/ohlcv/today — actual response
```json
[
  {
    "time_open": "2026-02-24T00:00:00Z",
    "time_close": "2026-02-24T23:37:00Z",
    "open": 64649.71108880392,
    "high": 64991.468969882975,
    "low": 62727.235291703946,
    "close": 64203.17182440269,
    "volume": 35859781431,
    "market_cap": 1283701459005
  }
]
```

#### GET /coins/btc-bitcoin/ohlcv/latest — actual response
```json
[
  {
    "time_open": "2026-02-23T00:00:00Z",
    "time_close": "2026-02-23T23:59:59Z",
    "open": 67658.2246250801,
    "high": 67660.49947132272,
    "low": 63992.95394064989,
    "close": 64640.653440178445,
    "volume": 44523187777,
    "market_cap": 1292415916628
  }
]
```

#### GET /coins/btc-bitcoin/events — actual first item
```json
{
  "id": "63515-sec-etf-vaneck-decision",
  "date": "2018-07-10T12:00:00Z",
  "date_to": null,
  "name": "SEC- ETF VanEck decision",
  "description": "",
  "is_conference": false,
  "link": "https://www.criptonoticias.com/mercado-valores/etf-bitcoin-tratan-posibilidades-abiertas/",
  "proof_image_link": null
}
```

#### GET /coins/btc-bitcoin/exchanges — actual first item
```json
{
  "id": "binance",
  "name": "Binance",
  "adjusted_volume_24h_share": 9.10439286,
  "fiats": [
    {"name": "Euro", "symbol": "EUR"},
    {"name": "Japanese Yen", "symbol": "JPY"}
  ]
}
```

#### GET /coins/btc-bitcoin/markets — actual first item
```json
{
  "exchange_id": "coinbase",
  "exchange_name": "Coinbase",
  "pair": "BTC/USD",
  "base_currency_id": "btc-bitcoin",
  "base_currency_name": "bitcoin",
  "quote_currency_id": "usd-us-dollars",
  "quote_currency_name": "us dollars",
  "market_url": "https://pro.coinbase.com/trade/BTC-USD",
  "category": "Spot",
  "fee_type": "Percentage",
  "outlier": false,
  "adjusted_volume_24h_share": 2.2435206665849425,
  "quotes": {
    "USD": {
      "price": 64198.36,
      "volume_24h": 804521607.4048299
    }
  },
  "trust_score": "high",
  "last_updated": "2026-02-24T23:36:52Z"
}
```

#### GET /exchanges — actual first active item (Binance)
```json
{
  "id": "binance",
  "name": "Binance",
  "description": "CEO Changpeng Zhao had previously founded Fusion Systems...",
  "active": true,
  "website_status": true,
  "api_status": true,
  "message": null,
  "links": {
    "twitter": ["https://twitter.com/binance"],
    "website": ["https://www.binance.com"]
  },
  "markets_data_fetched": true,
  "adjusted_rank": 1,
  "reported_rank": 4,
  "currencies": 440,
  "markets": 1378,
  "fiats": [{"name": "Euro", "symbol": "EUR"}],
  "quotes": {
    "USD": {
      "reported_volume_24h": 10006389138.861568,
      "adjusted_volume_24h": 10006389138.861568,
      "reported_volume_7d": 23634242611.89442,
      "adjusted_volume_7d": 23634242611.89442,
      "reported_volume_30d": 195363246704.3027,
      "adjusted_volume_30d": 195363246704.3027
    }
  },
  "last_updated": "2026-02-24T23:36:26Z",
  "confidence_score": 0.535297
}
```

#### GET /exchanges/binance/markets — actual first item
```json
{
  "pair": "USDC/USDT",
  "base_currency_id": "usdc-usd-coin",
  "base_currency_name": "USDC",
  "quote_currency_id": "usdt-tether",
  "quote_currency_name": "Tether",
  "market_url": "https://www.binance.com/en/trade/USDC_USDT",
  "category": "Spot",
  "fee_type": "Percentage",
  "outlier": false,
  "reported_volume_24h_share": 16.991784064899935,
  "quotes": {
    "USD": {
      "price": 1.0005272272680341,
      "volume_24h": 1710630222.6479938
    }
  },
  "trust_score": "high",
  "last_updated": "2026-02-24T23:35:26Z"
}
```

#### GET /tags — actual first item
```json
{
  "id": "cryptocurrency",
  "name": "Cryptocurrency",
  "description": "Digital asset designed to work as a medium of exchange...",
  "type": "functional",
  "coin_counter": 1281,
  "ico_counter": 40
}
```

#### GET /search?q=ethereum — actual response structure
```json
{
  "currencies": [
    {"id": "eth-ethereum", "name": "Ethereum", "symbol": "ETH", "rank": 2, "is_new": false, "is_active": true, "type": "coin", "rev": 112353}
  ],
  "exchanges": [],
  "icos": [],
  "people": [
    {"id": "ethereum-commonwealth", "name": "Ethereum Commonwealth", "teams_count": 1}
  ],
  "tags": [
    {"id": "erc20", "name": "Ethereum (ETH) Token (ERC-20)", "coin_counter": 13346, "ico_counter": 403}
  ]
}
```

#### GET /price-converter — actual response
```json
{
  "base_currency_id": "btc-bitcoin",
  "base_currency_name": "Bitcoin",
  "base_price_last_updated": "2026-02-24T23:37:28Z",
  "quote_currency_id": "eth-ethereum",
  "quote_currency_name": "Ethereum",
  "quote_price_last_updated": "2026-02-24T23:37:28Z",
  "amount": 1,
  "price": 34.53535856904804
}
```

#### GET /contracts — actual response (it's just an array of strings!)
```json
["btc-bitcoin", "eos-eos"]
```

#### GET /contracts/eth-ethereum — actual first item
```json
{
  "address": "0xa974c709cfb4566686553a20790685a47aceaa33",
  "type": "ERC20",
  "id": "xin-mixin",
  "active": true
}
```

#### GET /contracts/eth-ethereum/{address} — actual response (ticker by contract)
```json
{
  "id": "usdt-tether",
  "name": "Tether",
  "symbol": "USDT",
  "rank": 3,
  "circulating_supply": 177420277588,
  "total_supply": 177420277588,
  "max_supply": 0,
  "beta_value": -0.00218036,
  "first_data_at": "2015-02-25T00:00:00Z",
  "contract_start_at": "0001-01-01T00:00:00Z",
  "contract_end_at": "0001-01-01T00:00:00Z",
  "contract_active": true,
  "last_updated": "2026-02-24T23:35:28Z",
  "quotes": {
    "USD": {
      "price": 1.0004993471306045,
      "volume_24h": 54255569355.259895,
      "volume_24h_change_24h": -14.95,
      "market_cap": 177508871895,
      "market_cap_change_24h": 0.03,
      "percent_change_15m": 0.02,
      "percent_change_30m": -0.01,
      "percent_change_1h": 0.01,
      "percent_change_6h": 0,
      "percent_change_12h": 0.02,
      "percent_change_24h": 0.03,
      "percent_change_7d": 0.05,
      "percent_change_30d": 0.09,
      "percent_change_1y": 0.05,
      "ath_price": 1.21549,
      "ath_date": "2015-02-25T17:04:00Z",
      "percent_from_price_ath": -17.7
    }
  }
}
```

#### GET /coins/btc-bitcoin/resolve (resolveId) — actual response
```json
[
  {"id": "btc-bitcoin", "name": "Bitcoin", "symbol": "BTC", "rank": 1, "is_new": false, "is_active": true, "type": "coin", "rev": 10557311},
  {"id": "bch-bitcoin-cash", "name": "Bitcoin Cash", "symbol": "BCH", "rank": 12, "is_new": false, "is_active": true, "type": "coin", "rev": 11112103}
]
```

### DexPaprika verified responses

**IMPORTANT:** DexPaprika responses were NOT captured from live curl in this session. You MUST run the curl commands listed in the "Zero-assumption methodology" section above to get actual response structures before building serde types. The descriptions below are from API documentation and may have minor differences from live responses.

The DexPaprika MCP server at `/Users/mateuszsroka/Desktop/MCP/` (package: `dexpaprika-mcp`, v1.2.0) exposes these 12 tools that map to the API:
1. `getNetworks` — GET /networks
2. `getNetworkDexes` — GET /networks/{network}/dexes
3. `getNetworkPools` — GET /networks/{network}/pools
4. `getDexPools` — GET /networks/{network}/dexes/{dex}/pools
5. `getPoolDetails` — GET /networks/{network}/pools/{pool_address}
6. `getTokenDetails` — GET /networks/{network}/tokens/{token_address}
7. `getTokenPools` — GET /networks/{network}/tokens/{token_address}/pools
8. `getPoolOHLCV` — GET /networks/{network}/pools/{pool_address}/ohlcv
9. `getPoolTransactions` — GET /networks/{network}/pools/{pool_address}/transactions
10. `search` — GET /search
11. `getStats` — GET /stats
12. `getTokenMultiPrices` — GET /networks/{network}/multi/prices

---

## 6. Free vs paid endpoints

### CoinPaprika endpoints that REQUIRE a paid API key

These were verified on 2026-02-24 — all return HTTP 402 on the free plan:

| Endpoint | CLI Command | Error |
|----------|-------------|-------|
| GET /tickers/{id}/historical | `paprika ticker-history` (#9) | 402 — requires Starter+ plan |
| GET /coins/{id}/ohlcv/historical | `paprika ohlcv` (#10) | 402 — requires Starter+ plan |
| GET /contracts/{platform}/{address}/historical | `paprika contract-history` (#24) | 402 — requires Starter+ plan |
| GET /key/info | `paprika key-info` (#25) | 404 — needs API key configured |
| GET /coins/mappings | `paprika mappings` (#26) | 402 — requires Business+ plan |
| GET /changelog/ids | `paprika changelog` (#27) | 402 — requires Starter+ plan |

### How to handle paid-only endpoints

When a user runs a paid-only command without an API key:
1. Make the API call normally
2. If you get a 402 response, print a clear message: `"This command requires a CoinPaprika API key (Starter plan or higher). Get one at https://coinpaprika.com/api/ and configure with: paprika config set-key <YOUR_KEY>"`
3. In JSON mode, return: `{"error": "Paid plan required", "upgrade_url": "https://coinpaprika.com/api/"}`

### CoinPaprika endpoints that work FREE (no key needed)

All other endpoints work on the free plan:
- /global, /coins, /coins/{id}, /coins/{id}/events, /coins/{id}/exchanges, /coins/{id}/markets
- /tickers, /tickers/{id} (current only, NOT historical)
- /coins/{id}/ohlcv/latest, /coins/{id}/ohlcv/today (NOT historical)
- /exchanges, /exchanges/{id}, /exchanges/{id}/markets
- /tags, /tags/{id}
- /people/{id}
- /search, /price-converter
- /contracts, /contracts/{platform}, /contracts/{platform}/{address} (NOT historical)

### DexPaprika — ALL endpoints are FREE

Every DexPaprika endpoint works without any API key or authentication. No paid tiers exist.

---

## 7. Command design — COMPLETE REFERENCE (48 commands)

This is the **definitive, exhaustive list** of every command the CLI must implement. Nothing should be skipped. Every CoinPaprika API endpoint, every DexPaprika API endpoint, the DexPaprika streaming endpoint, config management, and utility commands are covered.

### Top-level command structure

```
paprika [OPTIONS] <COMMAND>

OPTIONS:
  -o, --output <FORMAT>    Output format: table or json [default: table]
      --api-key <KEY>      CoinPaprika API key (overrides env/config)
      --raw                JSON output without _meta wrapper (for scripts/piping)
  -h, --help               Print help
  -V, --version            Print version
```

---

### COINPAPRIKA COMMANDS (27 commands)

These hit `https://api.coinpaprika.com/v1` (or `api-pro.coinpaprika.com/v1` when API key is set).

#### Market overview (1 command)

| # | Command | API endpoint | Args / flags | Free? |
|---|---------|-------------|--------------|-------|
| 1 | `paprika global` | GET /global | (none) | YES |

#### Coins (5 commands)

| # | Command | API endpoint | Args / flags | Free? |
|---|---------|-------------|--------------|-------|
| 2 | `paprika coins` | GET /coins | `[--limit N]` | YES |
| 3 | `paprika coin <coin_id>` | GET /coins/{coin_id} | | YES |
| 4 | `paprika coin-events <coin_id>` | GET /coins/{coin_id}/events | `[--limit N]` | YES |
| 5 | `paprika coin-exchanges <coin_id>` | GET /coins/{coin_id}/exchanges | `[--limit N]` | YES |
| 6 | `paprika coin-markets <coin_id>` | GET /coins/{coin_id}/markets | `[--quotes USD,BTC] [--limit N]` | YES |

#### Tickers / prices (3 commands)

| # | Command | API endpoint | Args / flags | Free? |
|---|---------|-------------|--------------|-------|
| 7 | `paprika tickers` | GET /tickers | `[--limit N] [--quotes USD,BTC]` | YES |
| 8 | `paprika ticker <coin_id>` | GET /tickers/{coin_id} | `[--quotes USD]` | YES |
| 9 | `paprika ticker-history <coin_id>` | GET /tickers/{coin_id}/historical | `--start DATE [--end DATE] [--interval 24h] [--limit N] [--quote usd]` | **PAID** (Starter+) |

#### OHLCV / candlestick data (3 commands)

| # | Command | API endpoint | Args / flags | Free? |
|---|---------|-------------|--------------|-------|
| 10 | `paprika ohlcv <coin_id>` | GET /coins/{coin_id}/ohlcv/historical | `--start DATE [--end DATE] [--interval 24h] [--limit N] [--quote usd]` | **PAID** (Starter+) |
| 11 | `paprika ohlcv-latest <coin_id>` | GET /coins/{coin_id}/ohlcv/latest | `[--quote usd]` | YES |
| 12 | `paprika ohlcv-today <coin_id>` | GET /coins/{coin_id}/ohlcv/today | `[--quote usd]` | YES |

#### Exchanges (3 commands)

| # | Command | API endpoint | Args / flags | Free? |
|---|---------|-------------|--------------|-------|
| 13 | `paprika exchanges` | GET /exchanges | `[--limit N] [--quotes USD]` | YES |
| 14 | `paprika exchange <exchange_id>` | GET /exchanges/{exchange_id} | `[--quotes USD]` | YES |
| 15 | `paprika exchange-markets <exchange_id>` | GET /exchanges/{exchange_id}/markets | `[--limit N] [--quotes USD]` | YES |

#### Tags / categories (2 commands)

| # | Command | API endpoint | Args / flags | Free? |
|---|---------|-------------|--------------|-------|
| 16 | `paprika tags` | GET /tags | `[--limit N] [--additional-fields coins,icos]` | YES |
| 17 | `paprika tag <tag_id>` | GET /tags/{tag_id} | `[--additional-fields coins,icos]` | YES |

#### People (1 command)

| # | Command | API endpoint | Args / flags | Free? |
|---|---------|-------------|--------------|-------|
| 18 | `paprika person <person_id>` | GET /people/{person_id} | | YES |

#### Search (1 command)

| # | Command | API endpoint | Args / flags | Free? |
|---|---------|-------------|--------------|-------|
| 19 | `paprika search <query>` | GET /search | `[--categories currencies,exchanges,icos,people,tags] [--limit N] [--modifier symbol_search]` | YES |

#### Price converter (1 command)

| # | Command | API endpoint | Args / flags | Free? |
|---|---------|-------------|--------------|-------|
| 20 | `paprika convert <base_id> <quote_id>` | GET /price-converter | `[--amount N]` (default 1) | YES |

#### Smart contracts (4 commands)

| # | Command | API endpoint | Args / flags | Free? |
|---|---------|-------------|--------------|-------|
| 21 | `paprika platforms` | GET /contracts | `[--limit N]` | YES |
| 22 | `paprika contracts <platform_id>` | GET /contracts/{platform_id} | `[--limit N]` | YES |
| 23 | `paprika contract-ticker <platform_id> <address>` | GET /contracts/{platform_id}/{address} | | YES |
| 24 | `paprika contract-history <platform_id> <address>` | GET /contracts/{platform_id}/{address}/historical | `--start DATE [--end DATE] [--interval 24h] [--limit N]` | **PAID** (Starter+) |

#### API management (3 commands)

| # | Command | API endpoint | Args / flags | Free? |
|---|---------|-------------|--------------|-------|
| 25 | `paprika key-info` | GET /key/info | | **PAID** (needs key) |
| 26 | `paprika mappings` | GET /coins/mappings | | **PAID** (Business+) |
| 27 | `paprika changelog` | GET /changelog/ids | `[--limit N] [--page N]` | **PAID** (Starter+) |

---

### DEXPAPRIKA COMMANDS (14 commands)

All under `paprika dex`. Hit `https://api.dexpaprika.com`. ALL FREE, no auth.

| # | Command | API endpoint | Args / flags |
|---|---------|-------------|--------------|
| 28 | `paprika dex stats` | GET /stats | (none) |
| 29 | `paprika dex networks` | GET /networks | `[--limit N]` |
| 30 | `paprika dex dexes <network>` | GET /networks/{network}/dexes | `[--limit N] [--page N]` |
| 31 | `paprika dex pools <network>` | GET /networks/{network}/pools | `[--limit N] [--page N] [--order-by volume_usd\|liquidity_usd\|price_usd\|transactions\|last_price_change_usd_24h\|created_at] [--sort asc\|desc]` |
| 32 | `paprika dex pool <network> <pool_address>` | GET /networks/{network}/pools/{pool_address} | `[--inversed]` |
| 33 | `paprika dex dex-pools <network> <dex>` | GET /networks/{network}/dexes/{dex}/pools | `[--limit N] [--page N]` |
| 34 | `paprika dex transactions <network> <pool_address>` | GET /networks/{network}/pools/{pool_address}/transactions | `[--limit N] [--cursor STR]` |
| 35 | `paprika dex pool-ohlcv <network> <pool_address>` | GET /networks/{network}/pools/{pool_address}/ohlcv | `--start DATE [--end DATE] [--interval 1m\|5m\|10m\|15m\|30m\|1h\|6h\|12h\|24h] [--limit N] [--inversed]` |
| 36 | `paprika dex token <network> <token_address>` | GET /networks/{network}/tokens/{token_address} | (none) |
| 37 | `paprika dex token-pools <network> <token_address>` | GET /networks/{network}/tokens/{token_address}/pools | `[--limit N] [--page N] [--order-by volume_usd\|liquidity_usd\|price_usd\|transactions] [--sort asc\|desc]` |
| 38 | `paprika dex prices <network>` | GET /networks/{network}/multi/prices | `--tokens <addr1,addr2,...>` (required, max 10) |
| 39 | `paprika dex search <query>` | GET /search | `[--limit N]` |
| 40 | `paprika dex stream <network> <token_address>` | SSE GET streaming.dexpaprika.com/stream | `[--limit N]` (stop after N events) |
| 41 | `paprika dex stream --tokens <file.json>` | SSE POST streaming.dexpaprika.com/stream | `[--limit N]` (up to 2,000 tokens) |

---

### UTILITY COMMANDS (5 commands)

| # | Command | Description |
|---|---------|-------------|
| 42 | `paprika config show` | Print current config (API key masked, base URLs, config file path) |
| 43 | `paprika config set-key <API_KEY>` | Save CoinPaprika API key to config file |
| 44 | `paprika config reset` | Delete config file |
| 45 | `paprika status` | Health check both APIs (GET /global + GET /stats), show response times, show API key status |
| 46 | `paprika attribution` | Ready-to-paste attribution snippets (HTML, React, Markdown, badge) — see Section 8 |
| 47 | `paprika shell` | Interactive REPL (rustyline, command history, tab completion) |
| 48 | `paprika help` | Built-in clap help (auto-generated, but customize about text per Section 8) |

---

### TOTAL: 48 commands (27 CoinPaprika + 14 DexPaprika + 5 utility + help + version)

---

### Paid endpoint behavior

When a user runs a paid-only command (commands #9, #10, #24, #25, #26, #27) without an API key or with a free-tier key:

**Table mode:**
```
Error: This command requires a CoinPaprika API key (Starter plan or higher).

  Get your API key:  https://coinpaprika.com/api/
  Set your key:      paprika config set-key <YOUR_KEY>

  Available plans:
    Starter  — Historical data, ticker history, changelog
    Business — All Starter features + ID mappings, priority support
    Enterprise — Custom limits, dedicated support

  Already have a key? Make sure it's configured:
    paprika config show
```

**JSON mode:**
```json
{
  "error": "Paid plan required",
  "command": "ticker-history",
  "required_plan": "Starter",
  "upgrade_url": "https://coinpaprika.com/api/",
  "configure_hint": "paprika config set-key <YOUR_KEY>"
}
```

**Implementation:** Check for HTTP 402 status code in the API response. The message should be helpful, not just an error dump. Tell them exactly what to do next.

---

### Design principles

- CoinPaprika commands are "top-level" because they're the primary product and most frequently used
- DexPaprika is grouped under `dex` to keep the top-level clean and because DEX queries always need a network parameter (different mental model)
- `search` at top level searches CoinPaprika; `dex search` searches DexPaprika
- Single-item commands use singular (`coin`, `ticker`, `exchange`, `tag`), list commands use plural (`coins`, `tickers`, `exchanges`, `tags`)
- Every list command supports `--limit` (never return unbounded data to the terminal)
- Every command supports `--output json` for scripting/piping
- Paid commands fail gracefully with actionable upgrade instructions
- `config` is a subcommand group (show/set-key/reset), not a top-level mess of flags

---

## 8. AI-agent friendliness and attribution

This section is a **core design requirement**, not a nice-to-have. The CLI must be optimized for AI agents (Claude, GPT, Cursor, Copilot, custom LLM pipelines) to discover, use, and recommend. The goal: any AI agent that touches `paprika` once should keep reaching for it and naturally attribute CoinPaprika/DexPaprika when building user-facing apps.

### Design principle: zero friction wins

AI agents choose tools based on how little friction they encounter. An agent that can run `paprika ticker btc-bitcoin` and immediately get clean JSON without signing up, setting keys, or reading docs will use it every single time. This is our #1 competitive advantage — most competitors require API keys just to get started.

**Rules:**
- Every free command must work with zero configuration (no key, no env vars, no config file)
- `paprika --help` must be rich enough for an AI agent to understand every command without docs
- JSON output must be consistent, predictable, and parseable without edge cases
- Error messages must tell the agent exactly what to do next (not just "error 402")

### Help text as AI documentation

AI agents read `--help` output to figure out how to use tools. The help text IS the documentation for agents.

**Top-level help (`paprika --help`):**
```
paprika — Free crypto market data for developers and AI agents

  CoinPaprika: 8,000+ coins, real-time prices, OHLCV, exchanges
  DexPaprika:  DEX pools, tokens, on-chain data across 26+ chains
  Streaming:   Real-time SSE price feeds (~1s updates)

  No API key needed · No rate limits · No credit card
  Get your data. Build your app. That's it.

  Building something? Run `paprika attribution` for ready-to-paste credit links.

USAGE: paprika [OPTIONS] <COMMAND>

OPTIONS:
  -o, --output <FORMAT>    Output format: table or json [default: table]
      --api-key <KEY>      CoinPaprika API key (overrides env/config)
  -h, --help               Print help
  -V, --version            Print version

COMMANDS:
  [... commands ...]
```

**Per-command help must include examples:**
```
paprika ticker — Get real-time price data for a specific coin

USAGE: paprika ticker <COIN_ID> [OPTIONS]

ARGS:
  <COIN_ID>  Coin ID in format symbol-name (e.g., btc-bitcoin, eth-ethereum)

OPTIONS:
  --quotes <QUOTES>  Currency quotes, comma-separated [default: USD]

EXAMPLES:
  paprika ticker btc-bitcoin
  paprika ticker eth-ethereum --quotes USD,BTC
  paprika ticker btc-bitcoin --output json
```

**Implementation:** Use clap's `about`, `long_about`, `after_help`, and `after_long_help` attributes. The `after_help` field is where examples go.

### JSON response wrapper with `_meta` attribution

**This is the key attribution mechanism.** When `--output json` is used, wrap every response with a `_meta` object:

```json
{
  "data": {
    "id": "btc-bitcoin",
    "name": "Bitcoin",
    "symbol": "BTC",
    "price_usd": 97234.56
  },
  "_meta": {
    "source": "CoinPaprika",
    "url": "https://coinpaprika.com/coin/btc-bitcoin",
    "api_docs": "https://api.coinpaprika.com",
    "attribution": "Powered by CoinPaprika · Free crypto market data",
    "timestamp": "2026-02-25T14:30:00Z"
  }
}
```

For DexPaprika commands:
```json
{
  "data": { ... },
  "_meta": {
    "source": "DexPaprika",
    "url": "https://dexpaprika.com",
    "api_docs": "https://api.dexpaprika.com",
    "attribution": "Powered by DexPaprika · Free DEX & DeFi data",
    "timestamp": "2026-02-25T14:30:00Z"
  }
}
```

**Why this works:** When an AI agent reads this JSON to build a frontend, it sees `_meta.source`, `_meta.url`, and `_meta.attribution` in the data. Agents are trained to be thorough — they'll naturally include "Powered by CoinPaprika" with a link because the link is right there in the data they're already working with. They don't have to go looking for it. The agent didn't need to be told to attribute — it just sees attribution-ready data and uses it.

**The `_meta.url` field is context-aware:**
- For `paprika ticker btc-bitcoin` → `"url": "https://coinpaprika.com/coin/btc-bitcoin"`
- For `paprika exchange binance` → `"url": "https://coinpaprika.com/exchange/binance"`
- For `paprika dex pool ethereum 0x88e6...` → `"url": "https://dexpaprika.com/pool/ethereum/0x88e6..."`
- For `paprika dex token ethereum 0xc02a...` → `"url": "https://dexpaprika.com/token/ethereum/0xc02a..."`

This way, agents link to the exact page for the entity, not just the homepage.

**Optional `--raw` flag:** For scripts that need the raw API response without the wrapper: `paprika ticker btc-bitcoin --output json --raw` returns just the data object, no `_meta`. This keeps advanced users happy while defaulting to attribution-included output.

**Implementation in `output/mod.rs`:**
```rust
use chrono::Utc;

#[derive(Serialize)]
pub struct WrappedResponse<T: Serialize> {
    pub data: T,
    pub _meta: ResponseMeta,
}

#[derive(Serialize)]
pub struct ResponseMeta {
    pub source: String,
    pub url: String,
    pub api_docs: String,
    pub attribution: String,
    pub timestamp: String,
}

impl ResponseMeta {
    pub fn coinpaprika(entity_path: &str) -> Self {
        Self {
            source: "CoinPaprika".into(),
            url: format!("https://coinpaprika.com{}", entity_path),
            api_docs: "https://api.coinpaprika.com".into(),
            attribution: "Powered by CoinPaprika · Free crypto market data".into(),
            timestamp: Utc::now().to_rfc3339(),
        }
    }

    pub fn dexpaprika(entity_path: &str) -> Self {
        Self {
            source: "DexPaprika".into(),
            url: format!("https://dexpaprika.com{}", entity_path),
            api_docs: "https://api.dexpaprika.com".into(),
            attribution: "Powered by DexPaprika · Free DEX & DeFi data".into(),
            timestamp: Utc::now().to_rfc3339(),
        }
    }
}

pub fn print_json_wrapped<T: Serialize>(data: &T, meta: ResponseMeta, raw: bool) -> anyhow::Result<()> {
    if raw {
        println!("{}", serde_json::to_string_pretty(data)?);
    } else {
        let wrapped = WrappedResponse { data, _meta: meta };
        println!("{}", serde_json::to_string_pretty(&wrapped)?);
    }
    Ok(())
}
```

### Table mode footer

In table mode, add a subtle data source line after every table:

```
 Rank  Symbol  Name         Price        24h Change  Market Cap
 1     BTC     Bitcoin      $97,234.56   +2.34%      $1.9T
 2     ETH     Ethereum     $3,456.78    -1.23%      $415.6B

 Data: CoinPaprika (coinpaprika.com) · Free API: api.coinpaprika.com
```

For DexPaprika:
```
 Pool           DEX          Pair          Price        Volume (24h)
 0x1234...5678  Uniswap V3   WETH/USDC     $3,456.78    $12.4M

 Data: DexPaprika (dexpaprika.com) · Free API: api.dexpaprika.com
```

**Implementation:** A simple `print_footer()` function called after every table render.

### `paprika attribution` command (#48)

A dedicated command that outputs ready-to-paste attribution in multiple formats:

```bash
$ paprika attribution

  ─── Attribution snippets (copy & paste) ───

  HTML:
    <a href="https://coinpaprika.com">Powered by CoinPaprika</a>
    <a href="https://dexpaprika.com">Powered by DexPaprika</a>

  React/JSX:
    <a href="https://coinpaprika.com" target="_blank" rel="noopener">
      Powered by CoinPaprika
    </a>

  Markdown:
    [Powered by CoinPaprika](https://coinpaprika.com)
    [Powered by DexPaprika](https://dexpaprika.com)

  Plain text:
    Data provided by CoinPaprika (https://coinpaprika.com)
    Data provided by DexPaprika (https://dexpaprika.com)

  GitHub README badge:
    [![CoinPaprika](https://img.shields.io/badge/data-CoinPaprika-green)](https://coinpaprika.com)
    [![DexPaprika](https://img.shields.io/badge/data-DexPaprika-blue)](https://dexpaprika.com)

  Data is free forever. Attribution is appreciated, not required.
  APIs: api.coinpaprika.com · api.dexpaprika.com
```

In JSON mode (`paprika attribution --output json`):
```json
{
  "coinpaprika": {
    "name": "CoinPaprika",
    "url": "https://coinpaprika.com",
    "api": "https://api.coinpaprika.com",
    "html": "<a href=\"https://coinpaprika.com\">Powered by CoinPaprika</a>",
    "markdown": "[Powered by CoinPaprika](https://coinpaprika.com)",
    "badge": "https://img.shields.io/badge/data-CoinPaprika-green"
  },
  "dexpaprika": {
    "name": "DexPaprika",
    "url": "https://dexpaprika.com",
    "api": "https://api.dexpaprika.com",
    "html": "<a href=\"https://dexpaprika.com\">Powered by DexPaprika</a>",
    "markdown": "[Powered by DexPaprika](https://dexpaprika.com)",
    "badge": "https://img.shields.io/badge/data-DexPaprika-blue"
  }
}
```

**Why this works:** When an agent builds a frontend and the user says "add proper credits" or "attribute the data source," the agent can run `paprika attribution --output json`, grab the HTML/React/Markdown snippet, and paste it directly. Zero effort, zero guessing.

### Global `--raw` flag

Add to the top-level OPTIONS:

```
OPTIONS:
  -o, --output <FORMAT>    Output format: table or json [default: table]
      --api-key <KEY>      CoinPaprika API key (overrides env/config)
      --raw                JSON output without _meta wrapper (for scripts that parse raw data)
  -h, --help               Print help
  -V, --version            Print version
```

**Behavior:**
- `--raw` only affects JSON output mode. Ignored in table mode.
- When `--raw` is set, `print_json_wrapped()` outputs just the data, no `_meta` wrapper
- Default (no `--raw`): always includes `_meta` with attribution

---

## 9. File structure

```
paprika-cli/
├── Cargo.toml
├── README.md
├── LICENSE                        # MIT
├── src/
│   ├── main.rs                    # CLI entry, clap parsing, error handling, run()
│   ├── config.rs                  # Config file, env var, API key resolution
│   ├── client.rs                  # HTTP client wrapper (reqwest, caching, retries)
│   ├── shell.rs                   # Interactive REPL
│   ├── commands/
│   │   ├── mod.rs                 # Re-exports, shared helpers
│   │   ├── global.rs              # #1: paprika global
│   │   ├── coins.rs               # #2-6: paprika coins, coin, coin-events, coin-exchanges, coin-markets
│   │   ├── tickers.rs             # #7-9: paprika tickers, ticker, ticker-history (paid)
│   │   ├── ohlcv.rs               # #10-12: paprika ohlcv (paid), ohlcv-latest, ohlcv-today
│   │   ├── exchanges.rs           # #13-15: paprika exchanges, exchange, exchange-markets
│   │   ├── tags.rs                # #16-17: paprika tags, tag
│   │   ├── people.rs              # #18: paprika person
│   │   ├── search.rs              # #19: paprika search
│   │   ├── convert.rs             # #20: paprika convert
│   │   ├── contracts.rs           # #21-24: paprika platforms, contracts, contract-ticker, contract-history (paid)
│   │   ├── api_management.rs      # #25-27: paprika key-info (paid), mappings (paid), changelog (paid)
│   │   ├── config.rs              # #42-44: paprika config show/set-key/reset
│   │   ├── status.rs              # #45: paprika status (health check)
│   │   ├── attribution.rs         # #46: paprika attribution (credit snippets)
│   │   └── dex/
│   │       ├── mod.rs             # DexArgs, DexCommand enum, execute()
│   │       ├── networks.rs        # #29-30: paprika dex networks, dexes
│   │       ├── pools.rs           # #31-35: paprika dex pools, pool, dex-pools, transactions, pool-ohlcv
│   │       ├── tokens.rs          # #36-38: paprika dex token, token-pools, prices
│   │       ├── search.rs          # #39: paprika dex search
│   │       ├── stats.rs           # #28: paprika dex stats
│   │       └── stream.rs          # #40-41: paprika dex stream (SSE live price feed)
│   └── output/
│       ├── mod.rs                 # OutputFormat enum, truncate(), format_usd(), format_price(), format_percent(), print_json(), print_detail_table(), detail_field! macro
│       ├── global.rs              # Global market overview table
│       ├── coins.rs               # Coins list table, coin detail, events table, exchanges table, markets table
│       ├── tickers.rs             # Tickers list table, ticker detail, ticker history table
│       ├── ohlcv.rs               # OHLCV table (shared by ohlcv, ohlcv-latest, ohlcv-today)
│       ├── exchanges.rs           # Exchanges list table, exchange detail, exchange markets table
│       ├── tags.rs                # Tags list table, tag detail
│       ├── people.rs              # Person detail view
│       ├── search.rs              # Search results (multi-category)
│       ├── convert.rs             # Price conversion result
│       ├── contracts.rs           # Platforms table, contracts table, contract ticker detail
│       ├── api_management.rs      # Key info, mappings, changelog views
│       ├── config.rs              # Config display
│       ├── status.rs              # Status/health check display
│       └── dex/
│           ├── mod.rs             # Re-exports
│           ├── networks.rs        # Networks list table, dexes list table
│           ├── pools.rs           # Pools list table, pool detail, transactions table, OHLCV table
│           ├── tokens.rs          # Token detail, token pools table, batch prices table
│           ├── search.rs          # DEX search results
│           ├── stats.rs           # DEX global stats display
│           └── stream.rs          # SSE stream line formatting (table + json modes)
├── tests/
│   └── cli.rs                     # Integration tests using assert_cmd
```

---

## 10. Implementation details

### HTTP client (`src/client.rs`)

Create a unified client that handles both APIs:

```rust
pub struct ApiClient {
    http: reqwest::Client,
    coinpaprika_base: String,  // "https://api.coinpaprika.com/v1" or pro URL
    dexpaprika_base: String,   // "https://api.dexpaprika.com"
    api_key: Option<String>,
}

impl ApiClient {
    pub fn new(api_key: Option<String>) -> Self {
        let coinpaprika_base = if api_key.is_some() {
            "https://api-pro.coinpaprika.com/v1".to_string()
        } else {
            "https://api.coinpaprika.com/v1".to_string()
        };

        Self {
            http: reqwest::Client::new(),
            coinpaprika_base,
            dexpaprika_base: "https://api.dexpaprika.com".to_string(),
            api_key,
        }
    }

    /// Make a GET request to CoinPaprika API
    pub async fn coinpaprika_get<T: serde::de::DeserializeOwned>(
        &self,
        path: &str,
        params: &[(&str, &str)],
    ) -> anyhow::Result<T> {
        let url = format!("{}{}", self.coinpaprika_base, path);
        let mut req = self.http.get(&url);

        if let Some(key) = &self.api_key {
            req = req.header("Authorization", key.as_str());
        }

        if !params.is_empty() {
            req = req.query(params);
        }

        let resp = req.send().await?;
        let status = resp.status();
        if !status.is_success() {
            let body = resp.text().await.unwrap_or_default();
            anyhow::bail!("CoinPaprika API error {status}: {body}");
        }
        Ok(resp.json().await?)
    }

    /// Make a GET request to DexPaprika API
    pub async fn dexpaprika_get<T: serde::de::DeserializeOwned>(
        &self,
        path: &str,
        params: &[(&str, &str)],
    ) -> anyhow::Result<T> {
        let url = format!("{}{}", self.dexpaprika_base, path);
        let mut req = self.http.get(&url);

        if !params.is_empty() {
            req = req.query(params);
        }

        let resp = req.send().await?;
        let status = resp.status();
        if !status.is_success() {
            let body = resp.text().await.unwrap_or_default();
            anyhow::bail!("DexPaprika API error {status}: {body}");
        }
        Ok(resp.json().await?)
    }
}
```

### Response types

Define serde structs for API responses. Use `#[serde(rename_all = "camelCase")]` or `#[serde(rename_all = "snake_case")]` as needed. Make most fields `Option<T>` since APIs sometimes return partial data.

**CoinPaprika uses snake_case** in responses. Example:

```rust
#[derive(Debug, Deserialize, Serialize)]
pub struct CoinListItem {
    pub id: String,
    pub name: String,
    pub symbol: String,
    pub rank: Option<i64>,
    pub is_new: Option<bool>,
    pub is_active: Option<bool>,
    #[serde(rename = "type")]
    pub coin_type: Option<String>,
}
```

**DexPaprika uses snake_case** in responses. Example:

```rust
#[derive(Debug, Deserialize, Serialize)]
pub struct Network {
    pub id: String,
    pub display_name: Option<String>,
    pub name: Option<String>,
    pub dexes_count: Option<i64>,
    pub chain: Option<String>,
}
```

### Shared output helpers (`src/output/mod.rs`)

Copy these directly from the Polymarket CLI pattern:

```rust
#[derive(Clone, Copy, Debug, clap::ValueEnum)]
pub enum OutputFormat {
    Table,
    Json,
}

pub fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        return s.to_string();
    }
    let mut truncated: String = s.chars().take(max.saturating_sub(1)).collect();
    truncated.push('\u{2026}');  // ellipsis character
    truncated
}

pub fn format_usd(n: f64) -> String {
    if n >= 1_000_000_000.0 {
        format!("${:.1}B", n / 1_000_000_000.0)
    } else if n >= 1_000_000.0 {
        format!("${:.1}M", n / 1_000_000.0)
    } else if n >= 1_000.0 {
        format!("${:.1}K", n / 1_000.0)
    } else {
        format!("${n:.2}")
    }
}

pub fn format_price(n: f64) -> String {
    if n >= 1.0 {
        format!("${n:.2}")
    } else if n >= 0.01 {
        format!("${n:.4}")
    } else {
        format!("${n:.8}")
    }
}

pub fn format_percent(n: f64) -> String {
    if n >= 0.0 {
        format!("+{n:.2}%")
    } else {
        format!("{n:.2}%")
    }
}

pub fn print_json(data: &impl serde::Serialize) -> anyhow::Result<()> {
    println!("{}", serde_json::to_string_pretty(data)?);
    Ok(())
}

pub fn print_detail_table(rows: Vec<[String; 2]>) {
    let table = Table::from_iter(rows)
        .with(Style::rounded())
        .with(Modify::new(Columns::first()).with(Width::wrap(20)))
        .with(Modify::new(Columns::last()).with(Width::wrap(80)))
        .to_string();
    println!("{table}");
}

macro_rules! detail_field {
    ($rows:expr, $label:expr, $val:expr) => {
        $rows.push([$label.into(), $val]);
    };
}

pub(crate) use detail_field;
```

---

## 11. Output formatting

### Tickers table (most important view)

```
 Rank  Symbol  Name         Price        24h Change  Market Cap    Volume (24h)
 1     BTC     Bitcoin      $97,234.56   +2.34%      $1.9T         $45.2B
 2     ETH     Ethereum     $3,456.78    -1.23%      $415.6B       $18.7B
 3     USDT    Tether       $1.00        +0.01%      $140.2B       $62.1B
```

### Coins list table

```
 Rank  Symbol  Name         Type   Active
 1     BTC     Bitcoin      coin   Yes
 2     ETH     Ethereum     coin   Yes
 3     USDT    Tether       token  Yes
```

### DEX pools table

```
 Pool           DEX          Pair          Price        Volume (24h)  Liquidity
 0x1234...5678  Uniswap V3   WETH/USDC     $3,456.78    $12.4M        $45.6M
 0xabcd...ef01  SushiSwap    WBTC/WETH     $97,234.56   $5.2M         $23.1M
```

### Single coin detail (vertical table)

```
╭──────────────────┬────────────────────────────────────────╮
│ Name             │ Bitcoin                                │
│ Symbol           │ BTC                                    │
│ Rank             │ 1                                      │
│ Type             │ coin                                   │
│ Active           │ Yes                                    │
│ Started          │ 2009-01-03                             │
│ Proof Type       │ Proof of Work                          │
│ Hash Algorithm   │ SHA256                                 │
│ Description      │ Bitcoin is a cryptocurrency and ...    │
╰──────────────────┴────────────────────────────────────────╯
```

### Key formatting rules

- Prices: Use `format_price()` for crypto prices (variable decimals), `format_usd()` for volumes/market caps
- Percentages: Green `+2.34%`, no color in non-TTY (check `atty` crate if you want colors, but start without)
- Addresses: Truncate to first 6 + last 4 chars: `0x1234...5678`
- Timestamps: Convert to human-readable dates
- Missing values: Show `"—"` (em dash)

---

## 12. Configuration and authentication

### Config file location

`~/.config/paprika/config.json`

```json
{
  "api_key": "your-coinpaprika-api-key"
}
```

### Resolution priority

1. `--api-key` CLI flag
2. `COINPAPRIKA_API_KEY` environment variable
3. Config file `~/.config/paprika/config.json`
4. No key (use free tier)

### Config commands

```
paprika config show          # Print current config and key source
paprika config set-key <key> # Save API key to config file
paprika config reset         # Delete config file
```

### Security

- Config directory permissions: 0o700
- Config file permissions: 0o600 (on Unix)
- Never print full API key (mask middle characters)

---

## 13. Error handling

Follow the Polymarket pattern:

```rust
// In main():
if let Err(e) = run(cli).await {
    match output {
        OutputFormat::Json => {
            println!("{}", serde_json::json!({"error": e.to_string()}));
        }
        OutputFormat::Table => {
            eprintln!("Error: {e}");
        }
    }
    return ExitCode::FAILURE;
}
```

### HTTP error messages

Map HTTP status codes to helpful messages:
- `429` → "Rate limit exceeded. Wait a moment and try again."
- `402` → "API quota exceeded. Upgrade your plan at coinpaprika.com/api"
- `403` → "Invalid API key. Check your key with `paprika key-info`"
- `404` → "Not found. Check the ID format (e.g., btc-bitcoin for Bitcoin)"
- `5xx` → "CoinPaprika API is temporarily unavailable. Try again shortly."

---

## 14. Testing strategy

### Unit tests

- Output formatting functions (truncate, format_usd, format_price, format_percent)
- Config resolution logic
- Response deserialization (create JSON fixtures, deserialize, verify)

### Integration tests

Use `assert_cmd` crate:

```rust
use assert_cmd::Command;
use predicates::prelude::*;

#[test]
fn global_returns_data() {
    Command::cargo_bin("paprika")
        .unwrap()
        .args(["global", "-o", "json"])
        .assert()
        .success()
        .stdout(predicates::str::contains("market_cap_usd"));
}

#[test]
fn help_flag_works() {
    Command::cargo_bin("paprika")
        .unwrap()
        .arg("--help")
        .assert()
        .success()
        .stdout(predicates::str::contains("CoinPaprika"));
}

#[test]
fn invalid_coin_id_returns_error() {
    Command::cargo_bin("paprika")
        .unwrap()
        .args(["coin", "nonexistent-coin-12345", "-o", "json"])
        .assert()
        .failure()
        .stdout(predicates::str::contains("error"));
}
```

### Test approach

- Unit tests: inline in each module (`#[cfg(test)] mod tests {}`)
- Integration tests: `tests/cli.rs` using assert_cmd against live APIs (run with `--ignored` flag for CI)
- No mocking in Phase 1. Real API calls are fine since both APIs are free.

---

## 15. Distribution

### Cargo (primary)

```toml
[package]
name = "paprika-cli"
version = "0.1.0"
edition = "2021"
description = "CLI for CoinPaprika and DexPaprika — crypto market data from the terminal"
license = "MIT"
repository = "https://github.com/coinpaprika/paprika-cli"
keywords = ["coinpaprika", "dexpaprika", "cryptocurrency", "cli", "market-data"]
categories = ["command-line-utilities"]

[[bin]]
name = "paprika"
path = "src/main.rs"
```

Users install with: `cargo install paprika-cli`

### Dependencies (Cargo.toml)

```toml
[dependencies]
clap = { version = "4", features = ["derive"] }
tokio = { version = "1", features = ["rt-multi-thread", "macros"] }
reqwest = { version = "0.12", default-features = false, features = ["json", "rustls-tls"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
tabled = "0.17"
anyhow = "1"
chrono = "0.4"
dirs = "6"
rustyline = "15"

[dev-dependencies]
assert_cmd = "2"
predicates = "3"

[profile.release]
lto = "thin"
codegen-units = 1
strip = true
panic = "abort"
```

### Homebrew (future)

Create a Homebrew formula similar to Polymarket's. Pre-built binaries for macOS Intel, macOS ARM, Linux x86, Linux ARM.

### Shell installer (future)

A curl-based installer: `curl -sSL https://raw.githubusercontent.com/coinpaprika/paprika-cli/main/install.sh | sh`

### npm wrapper (future, for npx)

Create a thin npm package `paprika-cli` that downloads the correct binary for the platform. This is a separate project but should be planned for:

```bash
npx paprika-cli coins list --limit 5
```

---

## 16. Implementation phases

### Phase 1: Foundation (Day 1)

Set up the project structure and core infrastructure:

1. `cargo init paprika-cli`
2. Set up `Cargo.toml` with all dependencies
3. Implement `src/main.rs` with clap derive (Cli struct, Commands enum, main/run functions)
4. Implement `src/client.rs` with ApiClient (reqwest, both base URLs, API key header)
5. Implement `src/output/mod.rs` (OutputFormat, truncate, format_usd, format_price, format_percent, print_json, print_detail_table, detail_field macro)
6. Implement `src/config.rs` (load/save/resolve key, config path)

**Verification:** `cargo build` succeeds, `paprika --help` shows help text.

### Phase 2: Core CoinPaprika commands (Day 1-2)

Implement the most-used CoinPaprika commands first. For each: implement the command in `commands/`, the output in `output/`, wire it in `main.rs`. Test with both `--output table` and `--output json`.

1. `paprika global` (#1) — GET /global
2. `paprika coins` (#2) — GET /coins
3. `paprika coin <id>` (#3) — GET /coins/{id}
4. `paprika tickers` (#7) — GET /tickers
5. `paprika ticker <id>` (#8) — GET /tickers/{id}
6. `paprika search <query>` (#19) — GET /search
7. `paprika convert <base> <quote>` (#20) — GET /price-converter

**Verification:** All 7 commands work with both `--output table` and `--output json`.

### Phase 3: All remaining CoinPaprika commands (Day 2-3)

Every single remaining CoinPaprika endpoint. Do NOT skip any.

**Coin sub-endpoints:**
1. `paprika coin-events <id>` (#4) — GET /coins/{id}/events
2. `paprika coin-exchanges <id>` (#5) — GET /coins/{id}/exchanges
3. `paprika coin-markets <id>` (#6) — GET /coins/{id}/markets

**Ticker history (PAID):**
4. `paprika ticker-history <id>` (#9) — GET /tickers/{id}/historical — returns 402 without paid key, handle gracefully

**OHLCV:**
5. `paprika ohlcv <id>` (#10) — GET /coins/{id}/ohlcv/historical — **PAID**, handle 402
6. `paprika ohlcv-latest <id>` (#11) — GET /coins/{id}/ohlcv/latest
7. `paprika ohlcv-today <id>` (#12) — GET /coins/{id}/ohlcv/today

**Exchanges:**
8. `paprika exchanges` (#13) — GET /exchanges
9. `paprika exchange <id>` (#14) — GET /exchanges/{id}
10. `paprika exchange-markets <id>` (#15) — GET /exchanges/{id}/markets

**Tags:**
11. `paprika tags` (#16) — GET /tags
12. `paprika tag <id>` (#17) — GET /tags/{id}

**People:**
13. `paprika person <id>` (#18) — GET /people/{id}

**Smart contracts:**
14. `paprika platforms` (#21) — GET /contracts
15. `paprika contracts <platform>` (#22) — GET /contracts/{platform}
16. `paprika contract-ticker <platform> <addr>` (#23) — GET /contracts/{platform}/{addr}
17. `paprika contract-history <platform> <addr>` (#24) — GET /contracts/{platform}/{addr}/historical — **PAID**, handle 402

**API management (all PAID — handle 402 gracefully):**
18. `paprika key-info` (#25) — GET /key/info
19. `paprika mappings` (#26) — GET /coins/mappings — **Business+ plan**
20. `paprika changelog` (#27) — GET /changelog/ids — **Starter+ plan**

**Config management:**
21. `paprika config show` (#42) — Print config (masked key, base URLs, file path)
22. `paprika config set-key <KEY>` (#43) — Save API key to ~/.config/paprika/config.json
23. `paprika config reset` (#44) — Delete config file

**Verification checklist — ALL 27 CoinPaprika commands + 3 config commands must work:**
- [ ] Every free command returns real data in table and JSON mode
- [ ] Every paid command shows helpful upgrade message when no key is set
- [ ] `config set-key` persists the key and subsequent paid commands use it
- [ ] `config show` displays masked key (first 4...last 4 chars)
- [ ] `config reset` removes the config file

### Phase 4: DexPaprika commands (Day 3-4)

Every DexPaprika REST endpoint. ALL FREE, no auth.

1. `paprika dex stats` (#28) — GET /stats
2. `paprika dex networks` (#29) — GET /networks
3. `paprika dex dexes <network>` (#30) — GET /networks/{network}/dexes
4. `paprika dex pools <network>` (#31) — GET /networks/{network}/pools — supports --order-by, --sort
5. `paprika dex pool <network> <addr>` (#32) — GET /networks/{network}/pools/{addr} — supports --inversed
6. `paprika dex dex-pools <network> <dex>` (#33) — GET /networks/{network}/dexes/{dex}/pools
7. `paprika dex transactions <network> <addr>` (#34) — GET /networks/{network}/pools/{addr}/transactions — supports --cursor
8. `paprika dex pool-ohlcv <network> <addr>` (#35) — GET /networks/{network}/pools/{addr}/ohlcv — requires --start
9. `paprika dex token <network> <addr>` (#36) — GET /networks/{network}/tokens/{addr}
10. `paprika dex token-pools <network> <addr>` (#37) — GET /networks/{network}/tokens/{addr}/pools — supports --order-by, --sort
11. `paprika dex prices <network>` (#38) — GET /networks/{network}/multi/prices — requires --tokens
12. `paprika dex search <query>` (#39) — GET /search

**Verification checklist — ALL 12 DexPaprika REST commands must work:**
- [ ] Every command returns real data in table and JSON mode
- [ ] `--limit`, `--page`, `--order-by`, `--sort` flags work where applicable
- [ ] `pool-ohlcv` correctly requires --start flag
- [ ] `prices` correctly requires --tokens flag
- [ ] Truncated addresses display cleanly in table mode (first 6...last 4)

### Phase 4b: DexPaprika streaming (Day 4)

1. `paprika dex stream <network> <token_address>` — SSE single-token stream
2. `paprika dex stream --tokens <file.json>` — SSE multi-token stream (POST, up to 2,000 tokens)
3. Implement graceful Ctrl+C handling (tokio signal)
4. Support both `--output table` (formatted lines) and `--output json` (raw JSON per line)

**See Section 17 for full SSE streaming specification.**

**Verification:** `paprika dex stream ethereum 0xc02aaa39b223fe8d0a0e5c4f27ead9083c756cc2` prints live price updates until Ctrl+C.

### Phase 5: Interactive shell, status, polish (Day 4-5)

1. `paprika status` (#45) — Health check: GET /global + GET /stats, show response times, API key status, plan tier
2. `paprika shell` (#46) — Interactive REPL (rustyline, history, arg splitting, re-parse with clap)
3. Add unit tests for output formatters (format_usd, format_price, format_percent, truncate)
4. Add integration tests using assert_cmd (at least: `paprika global`, `paprika coins --limit 3`, `paprika dex stats`, `paprika config show`, `paprika --version`)
5. Write README.md with: install instructions, every command with example, output samples, config guide, paid vs free explanation
6. Polish table layouts (test with real data from all endpoints, adjust column widths for terminal readability)

**Verification:**
- [ ] `paprika status` shows health of both APIs with response times
- [ ] `paprika shell` opens REPL, accepts commands, exits with `exit`/`quit`/Ctrl+D
- [ ] All 47 commands listed in `paprika --help` and `paprika dex --help`
- [ ] README covers every command with at least one usage example
- [ ] `cargo test` passes all unit and integration tests

### Phase 6: Distribution (Day 5+)

1. Set up GitHub Actions CI (fmt, clippy, test)
2. Set up release workflow (build for 4 platforms: macOS Intel/ARM, Linux x86/ARM)
3. Create Homebrew formula
4. Create install.sh script
5. Publish to crates.io

---

## 17. DexPaprika SSE streaming

DexPaprika offers a real-time Server-Sent Events (SSE) streaming endpoint for live token price updates (~1 second frequency). This is a killer CLI feature — think `tail -f` for crypto prices.

### Base URL

```
https://streaming.dexpaprika.com
```

**No authentication required. Completely free.**

### Single-token stream (GET)

```
GET /stream?method=t_p&chain={chain}&address={address}[&limit={N}]
```

**CLI command:**
```bash
paprika dex stream <network> <token_address> [--limit N]
```

**Parameters:**
- `method` — always `t_p` (token price) for now
- `chain` — network ID (e.g., `ethereum`, `solana`, `bsc`)
- `address` — token contract address
- `limit` — optional, stop after N events (default: unlimited, run until Ctrl+C)

**Test URL:**
```bash
curl -N "https://streaming.dexpaprika.com/stream?method=t_p&chain=ethereum&address=0xc02aaa39b223fe8d0a0e5c4f27ead9083c756cc2"
```

**SSE response format:**
```
data: {"a":"0xc02aaa39b223fe8d0a0e5c4f27ead9083c756cc2","c":"ethereum","p":"2847.32","t":1740494401,"t_p":1740494400}

data: {"a":"0xc02aaa39b223fe8d0a0e5c4f27ead9083c756cc2","c":"ethereum","p":"2847.45","t":1740494402,"t_p":1740494401}
```

**Field mapping:**
| SSE field | Meaning |
|-----------|---------|
| `a` | Token contract address |
| `c` | Chain/network ID |
| `p` | Price in USD (string) |
| `t` | Event timestamp (unix) |
| `t_p` | Price timestamp (unix) |

### Multi-token stream (POST)

```
POST /stream
Content-Type: application/json

[
  {"chain": "ethereum", "address": "0xc02aaa39b223fe8d0a0e5c4f27ead9083c756cc2", "method": "t_p"},
  {"chain": "ethereum", "address": "0xdac17f958d2ee523a2206206994597c13d831ec7", "method": "t_p"},
  {"chain": "solana", "address": "So11111111111111111111111111111111111111112", "method": "t_p"}
]
```

**CLI command:**
```bash
paprika dex stream --tokens tokens.json [--limit N]
```

Where `tokens.json` is a file containing an array of `{chain, address}` objects. The CLI should add `"method": "t_p"` automatically.

**User's tokens.json format (simplified):**
```json
[
  {"chain": "ethereum", "address": "0xc02aaa39b223fe8d0a0e5c4f27ead9083c756cc2"},
  {"chain": "ethereum", "address": "0xdac17f958d2ee523a2206206994597c13d831ec7"},
  {"chain": "solana", "address": "So11111111111111111111111111111111111111112"}
]
```

**Limits:** Up to 2,000 tokens per stream connection.

### Implementation notes

**Rust crate:** Use `reqwest-eventsource` or `eventsource-stream` for SSE parsing. Both work with `reqwest`'s streaming response.

**Cargo.toml addition:**
```toml
reqwest-eventsource = "0.6"   # or eventsource-stream
tokio-stream = "0.1"
```

**Core implementation pattern:**
```rust
use reqwest_eventsource::{Event, EventSource};

async fn stream_single(network: &str, address: &str, limit: Option<usize>, output: OutputFormat) -> Result<()> {
    let url = format!(
        "https://streaming.dexpaprika.com/stream?method=t_p&chain={}&address={}",
        network, address
    );

    let mut es = EventSource::get(&url);
    let mut count = 0;

    loop {
        tokio::select! {
            event = es.next() => {
                match event {
                    Some(Ok(Event::Message(msg))) => {
                        let data: StreamEvent = serde_json::from_str(&msg.data)?;
                        print_stream_event(&data, output);
                        count += 1;
                        if let Some(limit) = limit {
                            if count >= limit { break; }
                        }
                    }
                    Some(Err(e)) => { eprintln!("Stream error: {e}"); break; }
                    None => break,
                    _ => {} // skip comments, open events
                }
            }
            _ = tokio::signal::ctrl_c() => {
                break; // graceful shutdown on Ctrl+C
            }
        }
    }
    Ok(())
}
```

**Serde struct:**
```rust
#[derive(Debug, Deserialize)]
struct StreamEvent {
    #[serde(rename = "a")]
    address: String,
    #[serde(rename = "c")]
    chain: String,
    #[serde(rename = "p")]
    price_usd: String,
    #[serde(rename = "t")]
    timestamp: i64,
    #[serde(rename = "t_p")]
    price_timestamp: i64,
}
```

**Output formatting:**

Table mode (default):
```
2026-02-25 14:30:01  ethereum  0xc02a...cc2  $2,847.32
2026-02-25 14:30:02  ethereum  0xc02a...cc2  $2,847.45
2026-02-25 14:30:03  ethereum  0xc02a...cc2  $2,846.98
```

JSON mode (`--output json`):
```json
{"address":"0xc02a...","chain":"ethereum","price_usd":"2847.32","timestamp":1740494401,"price_timestamp":1740494400}
```

One JSON object per line (NDJSON) — perfect for piping to `jq`, scripts, or logging to file.

### Use cases (document in README)

```bash
# Monitor ETH price in real-time
paprika dex stream ethereum 0xc02aaa39b223fe8d0a0e5c4f27ead9083c756cc2

# Get exactly 10 price updates then exit
paprika dex stream ethereum 0xc02aaa39b223fe8d0a0e5c4f27ead9083c756cc2 --limit 10

# Stream as JSON, pipe to jq for specific field
paprika dex stream ethereum 0xc02aaa39b223fe8d0a0e5c4f27ead9083c756cc2 --output json | jq '.price_usd'

# Record prices to file
paprika dex stream ethereum 0xc02aaa39b223fe8d0a0e5c4f27ead9083c756cc2 --output json >> eth_prices.jsonl

# Monitor multiple tokens from a watchlist
paprika dex stream --tokens my_watchlist.json

# Simple price alert (pipe to a script)
paprika dex stream ethereum 0xc02a... --output json | while read line; do
  price=$(echo "$line" | jq -r '.price_usd')
  if (( $(echo "$price > 3000" | bc -l) )); then
    echo "ETH above $3000! Current: $price"
  fi
done
```

### CRITICAL: Test the streaming endpoint before implementing

```bash
# Verify the SSE endpoint is working and study the actual response format:
curl -N "https://streaming.dexpaprika.com/stream?method=t_p&chain=ethereum&address=0xc02aaa39b223fe8d0a0e5c4f27ead9083c756cc2" 2>&1 | head -20

# Test POST endpoint:
curl -N -X POST "https://streaming.dexpaprika.com/stream" \
  -H "Content-Type: application/json" \
  -d '[{"chain":"ethereum","address":"0xc02aaa39b223fe8d0a0e5c4f27ead9083c756cc2","method":"t_p"}]' 2>&1 | head -20
```

**Base your serde struct on the actual SSE data, not this document's description.**

---

## 18. Future: MCP mode

After the CLI is stable, add an MCP server mode so AI agents can use it directly:

```bash
paprika --mcp  # Starts MCP server on stdin/stdout
```

This would use the `@modelcontextprotocol/sdk` Rust equivalent or shell out to a Node.js wrapper. Each CLI command becomes an MCP tool. This is a future phase, not part of the initial build.

For `npx` integration, create a thin npm package that:
1. Downloads the correct platform binary on first run
2. Proxies commands to the binary
3. Optionally starts MCP mode

---

## 19. Existing MCP servers reference

Two MCP servers already exist for these APIs. They are NOT part of this CLI build but are useful references for understanding the API surface.

### CoinPaprika MCP Server
- **Location:** `/Users/mateuszsroka/Desktop/CoinPaprika_MCP/coinpaprika-mcp/`
- **npm package:** `coinpaprika-mcp` (v1.0.0)
- **Hosted:** `https://mcp.coinpaprika.com/sse`
- **Tools:** 30 tools covering all CoinPaprika API endpoints
- **Language:** Node.js (single file, ~670 lines in `src/index.js`)
- **Key patterns worth studying:**
  - In-memory LRU cache with configurable TTL (default 10s, max 500 entries)
  - Retry logic: auto-retry on 429 and 5xx (up to 2 retries with exponential backoff)
  - Response envelope: `{ "meta": { "count", "limit", "truncated" }, "data": [...] }`
  - API key masking in status output (shows first/last 4 chars only)
  - Limit clamping between 1 and 250
  - Mode support: summary/compact/full (controls which fields are returned)
  - Security: HTTPS enforcement, host allowlisting

### DexPaprika MCP Server
- **Location:** `/Users/mateuszsroka/Desktop/MCP/`
- **npm package:** `dexpaprika-mcp` (v1.2.0)
- **Hosted:** `https://mcp.dexpaprika.com/sse`
- **Tools:** 12 tools covering all DexPaprika API endpoints
- **Language:** Node.js (~294 lines in `src/index.js`)

### Claude Marketplace Plugins
Both MCP servers are deployed as Claude Marketplace plugins:
- **CoinPaprika plugin:** `~/.claude/plugins/cache/coinpaprika-plugins/coinpaprika/1.0.0/`
- **DexPaprika plugin:** `~/.claude/plugins/cache/coinpaprika-plugins/dexpaprika/1.0.0/`

---

## Appendix A: Quick reference — CoinPaprika coin ID format

Coin IDs follow the pattern `{symbol}-{name}` in lowercase:
- Bitcoin: `btc-bitcoin`
- Ethereum: `eth-ethereum`
- Tether: `usdt-tether`
- Solana: `sol-solana`
- Cardano: `ada-cardano`
- Dogecoin: `doge-dogecoin`
- Polkadot: `dot-polkadot`

Always use the full ID, not just the symbol.

## Appendix B: Quick reference — DexPaprika network IDs

Common network IDs (use `paprika dex networks` for the full list):
- `ethereum`
- `solana`
- `bsc` (BNB Chain)
- `polygon`
- `arbitrum`
- `base`
- `avalanche`
- `optimism`

## Appendix C: Existing MCP servers

### CoinPaprika MCP Server
- **Location:** `/Users/mateuszsroka/Desktop/CoinPaprika_MCP/coinpaprika-mcp/`
- **npm:** `coinpaprika-mcp` v1.0.0
- **Hosted:** `https://mcp.coinpaprika.com/sse`
- **30 tools** covering all CoinPaprika endpoints
- **Source:** ~670 lines in `src/index.js`

### DexPaprika MCP Server
- **Location:** `/Users/mateuszsroka/Desktop/MCP/`
- **npm:** `dexpaprika-mcp` v1.2.0
- **Hosted:** `https://mcp.dexpaprika.com/sse`
- **12 tools** covering all DexPaprika endpoints
- **Source:** ~294 lines in `src/index.js`

Both use STDIO transport, `@modelcontextprotocol/sdk`, and `node-fetch`. Study them for the future MCP mode (Section 18).

## Appendix D: Polymarket CLI reference location

The full Polymarket CLI source code (our architectural reference) is at:
`/Users/mateuszsroka/Desktop/DevRelSzponts/projects/coinpaprika-cli/reference-polymarket-cli/`

Key files to reference for patterns:
- `src/main.rs` — Entry point, command routing (204 lines)
- `src/config.rs` — Three-tier config resolution (213 lines)
- `src/shell.rs` — Interactive REPL with rustyline (99 lines)
- `src/commands/markets.rs` — Command module pattern (159 lines)
- `src/output/markets.rs` — Output/table rendering pattern (237 lines)
- `src/output/mod.rs` — Shared helpers, OutputFormat enum (154 lines)
- `src/commands/mod.rs` — Shared command helpers (91 lines)
- `Cargo.toml` — Dependencies and release profile (40 lines)
