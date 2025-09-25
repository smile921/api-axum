use anyhow::Result;
use axum::http::header::REFERER;
use axum::http::{HeaderMap, HeaderValue};
use reqwest::header;
use serde::Serialize;
use std::time::{SystemTime, UNIX_EPOCH};

pub struct SseClient {
    host: String,
    main_host: String,
    port: u16,
    schema: String,
}

/// 入参
#[derive(Debug, Serialize)]
pub struct SseRzrqQuery<'a> {
    pub stock_code: Option<&'a str>, // 空字符串=全市场
    pub begin_date: &'a str,         // yyyyMMdd
    pub end_date: &'a str,           // yyyyMMdd
    pub page_no: u32,
    pub page_size: u32,
    pub ts: u128,
}

impl<'a> SseRzrqQuery<'a> {
    /// 构造 URL + 查询参数
    fn to_url(&self, client: &SseClient) -> String {
        let mut url = String::from(format!(
            "{}://{}/commonSoaQuery.do?",
            client.schema, client.host
        ));
        let query = [
            ("jsonCallBack", "jsonpCallback"),
            ("isPagination", "true"),
            ("pageHelp.pageSize", &self.page_size.to_string()),
            ("pageHelp.pageNo", &self.page_no.to_string()),
            ("pageHelp.beginPage", &self.page_no.to_string()),
            ("pageHelp.cacheSize", "1"),
            ("pageHelp.endPage", &self.page_no.to_string()),
            ("stockCode", self.stock_code.unwrap_or("")),
            ("beginDate", self.begin_date),
            ("endDate", self.end_date),
            ("sqlId", "RZRQ_HZ_INFO"),
            ("_", &self.ts.to_string()),
        ];
        // ?jsonCallBack=jsonpCallback&isPagination=true&pageHelp.pageSize=5
        // &pageHelp.pageNo=1&pageHelp.beginPage=1&pageHelp.cacheSize=1&pageHelp.endPage=1
        // &stockCode=&beginDate=20250801&endDate=20250924&sqlId=RZRQ_HZ_INFO
        // Referer: https://www.sse.com.cn/
        url.push_str(&serde_urlencoded::to_string(&query).unwrap());
        url
    }

    /// 发送请求，返回原始 JSON（已剥掉 jsonpCallback 外壳）
    pub async fn fetch_rzrq(query: &SseRzrqQuery<'_>, sseClient: &SseClient) -> Result<String> {
        let mut headers = HeaderMap::new();

        let referer = format!("{}://{}/", sseClient.schema, sseClient.host);
        headers.insert(
            REFERER,
            HeaderValue::from_str(&referer)?, // 运行时解析，返回
        );

        let client = reqwest::Client::builder()
            .default_headers(headers)
            .build()?;
        let full_url = query.to_url(sseClient);
        log::info!("Fetching data from {}", full_url);
        let resp = client.get(full_url).send().await?.text().await?;

        // 去掉 jsonpCallback(...)
        let json = resp
            .strip_prefix("jsonpCallback(")
            .and_then(|s| s.strip_suffix(')'))
            .unwrap_or(&resp);
        Ok(json.to_string())
    }

    pub async fn download_rzrq_xls(date: &str, sseClient: &SseClient) -> Result<Vec<u8>> {
        let BASE_URL = format!(
            "{}://{}/market/dealingdata/overview/margin/a/rzrqjygk",
            sseClient.schema, sseClient.main_host
        );
        let url = format!("{BASE_URL}{date}.xls");
        let client = reqwest::Client::builder()
            .redirect(reqwest::redirect::Policy::limited(10))
            .build()?;

        let mut headers = header::HeaderMap::new();
        let referer = format!("{}://{}/", sseClient.schema, sseClient.host);
        headers.insert(
            REFERER,
            HeaderValue::from_str(&referer)?, // 运行时解析，返回
        );
        headers.insert(header::USER_AGENT, HeaderValue::from_static("Mozilla/5.0"));

        let bytes = client
            .get(&url)
            .headers(headers)
            .send()
            .await?
            .error_for_status()?
            .bytes()
            .await?
            .to_vec();
        Ok(bytes)
    }
}
impl SseClient {
    pub fn new() -> Self {
        SseClient {
            host: "query.sse.com.cn".to_string(),
            main_host: "www.sse.com.cn".to_string(),
            port: 443,
            schema: "https".to_string(),
        }
    }

    pub async fn common_soa_query(&self, query: SseRzrqQuery<'_>) -> Result<String> {
        let json = SseRzrqQuery::fetch_rzrq(&query, self).await?;
        println!("{}", json);
        Ok(json)
    }
    ///  每天融资融券明细
    pub async fn download_rzrqjygk(&self, date: &str) -> Result<Vec<u8>> {
        let bytes = crate::proxy::sse_client::SseRzrqQuery::download_rzrq_xls(date, self).await;
        bytes
    }
}

// #[test]
#[tokio::test]
async fn test_common_soa_query() {
    let client = SseClient::new();
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis();
    let query = SseRzrqQuery {
        stock_code: None,
        begin_date: "20250801",
        end_date: "20250924",
        page_no: 1,
        page_size: 5,
        ts: ts,
    };
    let json = client.common_soa_query(query).await.unwrap();
    println!("{}", json);
}
#[test]
fn test_get_sys_timestamp() {
    use std::time::{SystemTime, UNIX_EPOCH};
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_millis(); // u64，毫秒级
    log::info!("current timestamp: {}", ts);
    println!("current timestamp : {}", ts);
}

#[tokio::test]
async fn test_download_rzrqjygk() {
    let client = SseClient::new();
    let date = "20250924";
    let bytes = client.download_rzrqjygk(date).await.unwrap();
    println!("bytes: {:?}", bytes.len());
}
