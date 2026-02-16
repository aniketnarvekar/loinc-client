use std::error::Error;

use log::debug;
use loinc_client::{Client, search::Request};

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    _ = env_logger::builder().try_init();

    let client = Client::from_env()?;

    let request = Request::builder("glucose")
        .limit(1)
        .include_filter_count(true)
        .build();

    let result = client.search_loinc().search(&request).await?;

    debug!("Loinc search result: {:#?}", result);

    Ok(())
}
