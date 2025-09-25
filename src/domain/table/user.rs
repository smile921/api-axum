use rbatis::{crud, impl_select_page};
use rbdc::DateTime;
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct User {
    pub id: Option<String>,
    pub name: Option<String>,
    pub password: Option<String>,
    pub create_date: Option<DateTime>,
}

crud!(User {}); // 自动生成 insert/update/delete/select_by_column...

impl_select_page!(User{select_page(name:&str,account:&str)=>
    "` where 0 = 0 `
    if name != '':
      ` and name like #{'%'+name+'%'}`
    if do_count == false:
     ` order by create_date desc`"});
