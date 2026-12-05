use serde::Serialize;

#[derive(Debug, Clone, Serialize)]
pub struct Client {
    pub id: Option<i64>,
    pub name: String,
    pub email: String,
    pub phone: String,
    pub address: String,
    pub tax_id: String,
    pub notes: String,
    pub created_at: String,
}

impl Client {
    pub fn new() -> Self {
        Self {
            id: None,
            name: String::new(),
            email: String::new(),
            phone: String::new(),
            address: String::new(),
            tax_id: String::new(),
            notes: String::new(),
            created_at: String::new(),
        }
    }
}

impl Default for Client {
    fn default() -> Self {
        Self::new()
    }
}
