//! Download a CSV dump from OpenCellID.
//!
//! Run with:
//!
//! ```sh
//! OPENCELLID_API_KEY=…  cargo run --example download_dump -- world
//! OPENCELLID_API_KEY=…  cargo run --example download_dump -- country 437
//! OPENCELLID_API_KEY=…  cargo run --example download_dump -- daily 2026-05-10
//! ```
//!
//! **Quota: 2 downloads per file per token per day.** Be mindful when testing.

use std::env;

use opencellid::{ClientBuilder, DumpKind};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "opencellid=debug,info".into()),
        )
        .init();

    let api_key = env::var("OPENCELLID_API_KEY")
        .map_err(|_| "set OPENCELLID_API_KEY to your OpenCellID token")?;

    let mut args = env::args().skip(1);
    let kind_arg = args.next().unwrap_or_else(|| "world".to_string());
    let (kind, default_path): (DumpKind, &str) = match kind_arg.as_str() {
        "world" => (DumpKind::World, "cell_towers.csv.gz"),
        "country" => {
            let mcc: u16 = args
                .next()
                .ok_or("country: pass MCC, e.g. 437")?
                .parse()?;
            let p = match mcc {
                437 => "kg_437.csv.gz",
                _ => "country.csv.gz",
            };
            (DumpKind::Country(mcc), p)
        }
        "daily" => {
            let date = args.next().ok_or("daily: pass YYYY-MM-DD")?;
            (DumpKind::Daily { date_utc: date }, "daily.csv.gz")
        }
        other => return Err(format!("unknown kind {other:?}").into()),
    };
    let path = args.next().unwrap_or_else(|| default_path.to_string());

    let client = ClientBuilder::new().api_key(api_key).build()?;
    let n = client.download_dump_to_path(kind, &path).await?;
    println!("downloaded {n} bytes to {path}");
    println!("decompress with: gunzip -k {path}");
    Ok(())
}
