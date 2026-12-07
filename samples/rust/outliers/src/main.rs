mod datasources_providers;
#[tokio::main]
async fn main() -> datasources::Result<()> {
    datasources_providers::register();
    for line in outliers::run().await? {
        println!("{line}");
    }
    Ok(())
}
