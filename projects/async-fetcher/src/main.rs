use std::env;
use std::time::Instant;

async fn fetch(client: &reqwest::Client, url: &str) -> Result<(String, u16, u64), String> {
    let start = Instant::now();
    let resp = client
        .get(url)
        .send()
        .await
        .map_err(|e| format!("{url}: {e}"))?;
    let status = resp.status().as_u16();
    let _bytes = resp.bytes().await.map_err(|e| format!("{url}: {e}"))?;
    let ms = start.elapsed().as_millis() as u64;
    Ok((url.to_string(), status, ms))
}

#[tokio::main]
async fn main() {
    let mut urls: Vec<String> = env::args().skip(1).collect();
    if urls.is_empty() {
        urls = vec![
            "https://example.com".into(),
            "https://www.rust-lang.org".into(),
        ];
    }

    let client = reqwest::Client::new();
    let start = Instant::now();

    let mut handles = Vec::new();
    for url in urls {
        let client = client.clone();
        handles.push(tokio::spawn(async move { fetch(&client, &url).await }));
    }

    for h in handles {
        match h.await {
            Ok(Ok((url, status, ms))) => println!("{status} {ms:>5}ms  {url}"),
            Ok(Err(e)) => eprintln!("fail {e}"),
            Err(e) => eprintln!("join error {e}"),
        }
    }

    println!("total wall: {:?}", start.elapsed());
}
