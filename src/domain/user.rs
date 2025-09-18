use serde::{Deserialize, Serialize};
use rbatis::crud::CRUD;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct User {
    pub id: Option<i64>,
    pub name: String,
}
crud!(User {}); // 自动生成 insert/update/delete/select_by_column...