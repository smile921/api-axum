// use crate::domain::table::{LoginCheck};
// use crate::domain::vo::rbac::SysRoleVO;
use crate::context::CONTEXT;
use crate::domain::table::user::User;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize, utoipa::ToSchema)]
pub struct UserVO {
    pub id: Option<String>,
    pub password: Option<String>,
    pub name: Option<String>,
    pub create_date: Option<String>,
}

impl From<User> for UserVO {
    fn from(arg: User) -> Self {
        Self {
            id: arg.id,
            password: arg.password,
            name: arg.name,
            create_date: arg
                .create_date
                .map(|v| v.format(&CONTEXT.config.datetime_format)),
        }
    }
}
