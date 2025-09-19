use crate::context::CONTEXT;
use crate::domain::dto::user::{UserAddDTO, UserPageDTO};
use crate::domain::table::user::User;
use crate::domain::vo::user::UserVO;
use crate::error::{Error, Result};
use crate::{error_info, pool};
use rbatis::page::{Page, PageRequest};
use rbatis::rbdc::DateTime;
use rbs::value;
use std::time::Duration;

const CACHE_KEY_RETRY: &'static str = "login:login_retry";

///Background User Service
pub struct UserService {}

impl UserService {
    pub async fn page(&self, arg: &UserPageDTO) -> Result<Page<UserVO>> {
        let user_page: Page<User> = User::select_page(
            pool!(),
            &PageRequest::from(arg),
            arg.name.as_deref().unwrap_or_default(),
            arg.account.as_deref().unwrap_or_default(),
        )
        .await?;
        let page = Page::<UserVO>::from(user_page);
        Ok(page)
    }

    pub async fn add(&self, arg: &UserAddDTO) -> Result<u64> {
        let user = User::from(arg.clone());
        let msg: String = error_info!("user_and_name_cannot_empty")
            .unwrap()
            .to_string();
        if arg.name.is_none() || arg.name.as_deref().unwrap_or_default().is_empty() {
            return Err(Error::from(msg));
        }
        let old_user = self
            .find_by_name(arg.name.as_deref().unwrap_or_default())
            .await?;
        if old_user.is_some() {
            let msg = format!(
                "用户账户:{}已存在!",
                arg.name.as_deref().unwrap_or_default()
            );
            return Err(Error::from(msg));
        }
        log::info!("insert user {}", user.name.as_deref().unwrap_or_default());
        let row = User::insert(pool!(), &user).await?.rows_affected;
        Ok(row)
    }

    pub async fn find(&self, id: &str) -> Result<Option<User>> {
        Ok(User::select_by_map(pool!(), value! {"id":id})
            .await?
            .into_iter()
            .next())
    }

    pub async fn find_by_name(&self, name: &str) -> Result<Option<User>> {
        Ok(User::select_by_map(pool!(), value! {"name": name})
            .await?
            .into_iter()
            .next())
    }
}
