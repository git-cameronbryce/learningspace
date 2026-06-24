use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize)]
pub struct Params {
    pub name: Option<String>,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "PascalCase")]
pub struct Server {
    pub map_name: String,
    pub name: String,
}
