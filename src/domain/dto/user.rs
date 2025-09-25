// use crate::domain::table::{LoginCheck};
use crate::domain::table::user::User;
use crate::util::password_encoder::PasswordEncoder;
use rbatis::object_id::ObjectId;
use rbatis::rbdc::DateTime;
use rbatis::PageRequest;
use serde::{Deserialize, Serialize};
use utoipa::IntoParams;

#[derive(Serialize, Deserialize, Clone, Debug, utoipa::ToSchema)]
pub struct UserAddDTO {
    pub account: Option<String>,
    pub password: Option<String>,
    pub name: Option<String>,
    pub role_id: Option<String>,
    pub state: Option<i32>,
}

impl From<UserAddDTO> for User {
    fn from(arg: UserAddDTO) -> Self {
        User {
            id: ObjectId::new().to_string().into(),
            password: PasswordEncoder::encode(&arg.password.unwrap_or_default()).into(),
            name: arg.name.clone(),
            create_date: DateTime::now().into(),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, utoipa::ToSchema)]
pub struct UserEditDTO {
    pub id: Option<String>,
    pub account: Option<String>,
    pub password: Option<String>,
    pub name: Option<String>,
    pub state: Option<i32>,
    pub role_id: Option<String>,
}

impl From<UserEditDTO> for User {
    fn from(arg: UserEditDTO) -> Self {
        User {
            id: arg.id,
            password: arg.password,
            name: arg.name,
            create_date: None,
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, IntoParams)]
pub struct UserPageDTO {
    pub page_no: Option<u64>,
    pub page_size: Option<u64>,
    pub account: Option<String>,
    pub name: Option<String>,
}

impl From<&UserPageDTO> for PageRequest {
    fn from(arg: &UserPageDTO) -> Self {
        PageRequest::new(arg.page_no.unwrap_or(1), arg.page_size.unwrap_or(10))
    }
}
