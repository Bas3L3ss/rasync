use std::future::Future;

use reqwest::Response;

use crate::tests::Html;

pub fn page_title(url: &str) -> impl Future<Output = Option<String>> {
    async move {
        let text = get(url).await.text().await.unwrap();
        Html::parse(&text)
            .select_first("title")
            .map(|title| title.inner_html())
    }
}

pub async fn get(url: &str) -> Response {
    reqwest::get(url).await.unwrap()
}
