pub mod stats;
pub mod networks;
pub mod pools;
pub mod tokens;
pub mod search;
pub mod stream;

use clap::Subcommand;

use crate::client::ApiClient;
use crate::output::OutputFormat;

#[derive(Subcommand)]
pub enum DexCommand {
    /// DexPaprika global stats (networks, DEXes, pools, tokens counts)
    Stats,

    /// List all supported networks/chains
    #[command(after_help = "EXAMPLES:\n  paprika dex networks")]
    Networks,

    /// List DEXes on a network
    #[command(after_help = "EXAMPLES:\n  paprika dex dexes ethereum --limit 10")]
    Dexes {
        /// Network ID (e.g., ethereum, solana, bsc)
        network: String,
        /// Maximum number of results
        #[arg(long, default_value = "10")]
        limit: usize,
        /// Page number (0-indexed)
        #[arg(long, default_value = "0")]
        page: usize,
    },

    /// List top pools on a network
    #[command(after_help = "EXAMPLES:\n  paprika dex pools ethereum --limit 5\n  paprika dex pools solana --order-by volume_usd --sort desc")]
    Pools {
        /// Network ID (e.g., ethereum, solana)
        network: String,
        /// Maximum number of results
        #[arg(long, default_value = "10")]
        limit: usize,
        /// Page number (0-indexed)
        #[arg(long, default_value = "0")]
        page: usize,
        /// Order by field
        #[arg(long, default_value = "volume_usd")]
        order_by: String,
        /// Sort order
        #[arg(long, default_value = "desc")]
        sort: String,
    },

    /// Get detailed info about a specific pool
    #[command(after_help = "EXAMPLES:\n  paprika dex pool ethereum 0x88e6a0c2ddd26feeb64f039a2c41296fcb3f5640")]
    Pool {
        /// Network ID
        network: String,
        /// Pool contract address
        pool_address: String,
        /// Invert the price ratio
        #[arg(long)]
        inversed: bool,
    },

    /// List pools on a specific DEX
    #[command(name = "dex-pools", after_help = "EXAMPLES:\n  paprika dex dex-pools ethereum uniswap_v3 --limit 5")]
    DexPools {
        /// Network ID
        network: String,
        /// DEX identifier (e.g., uniswap_v3, sushiswap)
        dex: String,
        /// Maximum number of results
        #[arg(long, default_value = "10")]
        limit: usize,
        /// Page number (0-indexed)
        #[arg(long, default_value = "0")]
        page: usize,
    },

    /// Get recent transactions for a pool
    #[command(after_help = "EXAMPLES:\n  paprika dex transactions ethereum 0x88e6a0c2ddd26feeb64f039a2c41296fcb3f5640 --limit 20")]
    Transactions {
        /// Network ID
        network: String,
        /// Pool contract address
        pool_address: String,
        /// Maximum number of results
        #[arg(long, default_value = "10")]
        limit: usize,
        /// Cursor for pagination
        #[arg(long)]
        cursor: Option<String>,
    },

    /// Get OHLCV data for a pool
    #[command(name = "pool-ohlcv", after_help = "EXAMPLES:\n  paprika dex pool-ohlcv ethereum 0x88e6a0c2ddd26feeb64f039a2c41296fcb3f5640 --start 2025-01-01")]
    PoolOhlcv {
        /// Network ID
        network: String,
        /// Pool contract address
        pool_address: String,
        /// Start date (unix timestamp, RFC3339, or yyyy-mm-dd)
        #[arg(long)]
        start: String,
        /// End date
        #[arg(long)]
        end: Option<String>,
        /// Interval (1m, 5m, 10m, 15m, 30m, 1h, 6h, 12h, 24h)
        #[arg(long, default_value = "24h")]
        interval: String,
        /// Maximum number of data points (max 366)
        #[arg(long, default_value = "50")]
        limit: usize,
        /// Invert the price ratio
        #[arg(long)]
        inversed: bool,
    },

    /// Get detailed info about a token
    #[command(after_help = "EXAMPLES:\n  paprika dex token ethereum 0xc02aaa39b223fe8d0a0e5c4f27ead9083c756cc2")]
    Token {
        /// Network ID
        network: String,
        /// Token contract address
        token_address: String,
    },

    /// Get pools containing a token
    #[command(name = "token-pools", after_help = "EXAMPLES:\n  paprika dex token-pools ethereum 0xc02aaa39b223fe8d0a0e5c4f27ead9083c756cc2 --limit 5")]
    TokenPools {
        /// Network ID
        network: String,
        /// Token contract address
        token_address: String,
        /// Maximum number of results
        #[arg(long, default_value = "10")]
        limit: usize,
        /// Page number (0-indexed)
        #[arg(long, default_value = "0")]
        page: usize,
        /// Order by field
        #[arg(long, default_value = "volume_usd")]
        order_by: String,
        /// Sort order
        #[arg(long, default_value = "desc")]
        sort: String,
    },

    /// Get batch prices for multiple tokens
    #[command(after_help = "EXAMPLES:\n  paprika dex prices ethereum --tokens 0xc02aaa39b223fe8d0a0e5c4f27ead9083c756cc2,0xdac17f958d2ee523a2206206994597c13d831ec7")]
    Prices {
        /// Network ID
        network: String,
        /// Comma-separated token addresses (max 10)
        #[arg(long)]
        tokens: String,
    },

    /// Search for tokens, pools, and DEXes across all networks
    #[command(name = "search", after_help = "EXAMPLES:\n  paprika dex search uniswap\n  paprika dex search bitcoin")]
    Search {
        /// Search query
        query: String,
    },

    /// Stream real-time token prices via SSE
    #[command(after_help = "EXAMPLES:\n  paprika dex stream ethereum 0xc02aaa39b223fe8d0a0e5c4f27ead9083c756cc2\n  paprika dex stream --tokens watchlist.json --limit 100")]
    Stream {
        /// Network ID (for single-token stream)
        network: Option<String>,
        /// Token contract address (for single-token stream)
        token_address: Option<String>,
        /// Path to JSON file with token list (for multi-token stream)
        #[arg(long)]
        tokens: Option<String>,
        /// Stop after N events (default: unlimited, Ctrl+C to stop)
        #[arg(long)]
        limit: Option<usize>,
    },
}

pub async fn execute(client: &ApiClient, cmd: DexCommand, output: OutputFormat, raw: bool) -> anyhow::Result<()> {
    match cmd {
        DexCommand::Stats => stats::execute(client, output, raw).await,
        DexCommand::Networks => networks::execute_networks(client, output, raw).await,
        DexCommand::Dexes { network, limit, page } => networks::execute_dexes(client, &network, limit, page, output, raw).await,
        DexCommand::Pools { network, limit, page, order_by, sort } => {
            pools::execute_pools(client, &network, limit, page, &order_by, &sort, output, raw).await
        }
        DexCommand::Pool { network, pool_address, inversed } => {
            pools::execute_pool_detail(client, &network, &pool_address, inversed, output, raw).await
        }
        DexCommand::DexPools { network, dex, limit, page } => {
            pools::execute_dex_pools(client, &network, &dex, limit, page, output, raw).await
        }
        DexCommand::Transactions { network, pool_address, limit, cursor } => {
            pools::execute_transactions(client, &network, &pool_address, limit, cursor.as_deref(), output, raw).await
        }
        DexCommand::PoolOhlcv { network, pool_address, start, end, interval, limit, inversed } => {
            pools::execute_ohlcv(client, &network, &pool_address, &start, end.as_deref(), &interval, limit, inversed, output, raw).await
        }
        DexCommand::Token { network, token_address } => {
            tokens::execute_token(client, &network, &token_address, output, raw).await
        }
        DexCommand::TokenPools { network, token_address, limit, page, order_by, sort } => {
            tokens::execute_token_pools(client, &network, &token_address, limit, page, &order_by, &sort, output, raw).await
        }
        DexCommand::Prices { network, tokens } => {
            tokens::execute_prices(client, &network, &tokens, output, raw).await
        }
        DexCommand::Search { query } => search::execute(client, &query, output, raw).await,
        DexCommand::Stream { network, token_address, tokens, limit } => {
            stream::execute(client, network.as_deref(), token_address.as_deref(), tokens.as_deref(), limit, output).await
        }
    }
}
