use crate::models::{Params, Server};

async fn filter() -> Result<Vec<Server>, reqwest::Error> {
    let url = "https://cdn2.arkdedicated.com/servers/asa/unofficialserverlist.json";
    let body = reqwest::get(url).await?.json::<Vec<Server>>().await?;

    Ok(body)
}

pub async fn get(params: Params) -> Vec<Server> {
    let servers: Vec<Server> = match filter().await {
        Ok(res) => res
            .into_iter()
            .filter(|s| s.name.contains("server"))
            .collect(),

        Err(_) => vec![],
    };

    servers
}
