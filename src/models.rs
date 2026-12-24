use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]

pub struct Note {
    pub id: usize,
    pub title: String,
    pub author: String,
    pub body: String,
}

