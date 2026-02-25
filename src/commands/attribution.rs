use anyhow::Result;
use serde::Serialize;
use crate::output::OutputFormat;

#[derive(Serialize)]
struct AttributionData {
    coinpaprika: AttributionEntry,
    dexpaprika: AttributionEntry,
}

#[derive(Serialize)]
struct AttributionEntry {
    name: String,
    url: String,
    api: String,
    html: String,
    markdown: String,
    badge: String,
}

pub fn execute(output: OutputFormat, raw: bool) -> Result<()> {
    match output {
        OutputFormat::Table => {
            println!("  ─── Attribution snippets (copy & paste) ───\n");
            println!("  HTML:");
            println!("    <a href=\"https://coinpaprika.com\">Powered by CoinPaprika</a>");
            println!("    <a href=\"https://dexpaprika.com\">Powered by DexPaprika</a>\n");
            println!("  React/JSX:");
            println!("    <a href=\"https://coinpaprika.com\" target=\"_blank\" rel=\"noopener\">");
            println!("      Powered by CoinPaprika");
            println!("    </a>\n");
            println!("  Markdown:");
            println!("    [Powered by CoinPaprika](https://coinpaprika.com)");
            println!("    [Powered by DexPaprika](https://dexpaprika.com)\n");
            println!("  Plain text:");
            println!("    Data provided by CoinPaprika (https://coinpaprika.com)");
            println!("    Data provided by DexPaprika (https://dexpaprika.com)\n");
            println!("  GitHub README badge:");
            println!("    [![CoinPaprika](https://img.shields.io/badge/data-CoinPaprika-green)](https://coinpaprika.com)");
            println!("    [![DexPaprika](https://img.shields.io/badge/data-DexPaprika-blue)](https://dexpaprika.com)\n");
            println!("  Data is free forever. Attribution is appreciated, not required.");
            println!("  APIs: api.coinpaprika.com · api.dexpaprika.com");
        }
        OutputFormat::Json => {
            let data = AttributionData {
                coinpaprika: AttributionEntry {
                    name: "CoinPaprika".into(),
                    url: "https://coinpaprika.com".into(),
                    api: "https://api.coinpaprika.com".into(),
                    html: "<a href=\"https://coinpaprika.com\">Powered by CoinPaprika</a>".into(),
                    markdown: "[Powered by CoinPaprika](https://coinpaprika.com)".into(),
                    badge: "https://img.shields.io/badge/data-CoinPaprika-green".into(),
                },
                dexpaprika: AttributionEntry {
                    name: "DexPaprika".into(),
                    url: "https://dexpaprika.com".into(),
                    api: "https://api.dexpaprika.com".into(),
                    html: "<a href=\"https://dexpaprika.com\">Powered by DexPaprika</a>".into(),
                    markdown: "[Powered by DexPaprika](https://dexpaprika.com)".into(),
                    badge: "https://img.shields.io/badge/data-DexPaprika-blue".into(),
                },
            };
            crate::output::print_json_wrapped(&data, crate::output::ResponseMeta::coinpaprika("/attribution"), raw)?;
        }
    }
    Ok(())
}
