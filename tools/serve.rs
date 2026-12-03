mod site;

use axum::{extract::State, response::Html, routing::get, Router};
use clap::Parser;
use std::{
    fs, io,
    sync::{
        atomic::{AtomicU64, Ordering},
        Arc,
    },
    time::{Duration, SystemTime},
};
use tokio::net::TcpListener;
use tower_http::services::ServeDir;

#[derive(Parser)]
struct Options {
    #[arg(long, default_value="127.0.0.1", num_args=0..=1, default_missing_value="0.0.0.0")]
    host: String,
    #[arg(long)]
    port: Option<u16>,
    #[arg(long)]
    preview: bool,
    #[arg(long = "outDir", default_value = "dist")]
    directory: std::path::PathBuf,
    #[arg(long = "strictPort", alias = "strict-port")]
    strict_port: bool,
}

fn timestamps() -> Vec<Option<SystemTime>> {
    let mut files = vec![std::path::PathBuf::from("index.html")];
    for dir in [
        "src",
        "public",
        "public/models",
        "public/motions",
        "public/characters",
        "public/portraits",
    ] {
        if let Ok(entries) = fs::read_dir(dir) {
            files.extend(entries.flatten().map(|entry| entry.path()));
        }
    }
    files.sort();
    files
        .iter()
        .map(|p| fs::metadata(p).and_then(|m| m.modified()).ok())
        .collect()
}

async fn check_host(
    request: axum::extract::Request,
    next: axum::middleware::Next,
) -> Result<axum::response::Response, axum::http::StatusCode> {
    let allowed = request
        .headers()
        .get(axum::http::header::HOST)
        .and_then(|value| value.to_str().ok())
        .and_then(|host| host.parse::<axum::http::uri::Authority>().ok())
        .is_some_and(|authority| {
            let host = authority.host().trim_matches(['[', ']']);
            host.eq_ignore_ascii_case("localhost")
                || host.to_ascii_lowercase().ends_with(".localhost")
                || host.parse::<std::net::IpAddr>().is_ok()
        });
    if allowed || std::env::var("TUNNEL").as_deref() == Ok("1") {
        Ok(next.run(request).await)
    } else {
        Err(axum::http::StatusCode::FORBIDDEN)
    }
}

async fn index(
    State(revision): State<Arc<AtomicU64>>,
) -> Result<Html<String>, axum::http::StatusCode> {
    let html = fs::read_to_string("dist/index.html")
        .map_err(|_| axum::http::StatusCode::INTERNAL_SERVER_ERROR)?;
    let script = format!(
        r#"<script>const revision="{}";setInterval(async()=>{{try{{if((await (await fetch('/__revision',{{cache:'no-store'}})).text())!==revision) location.reload()}}catch{{}}}},500)</script></body>"#,
        revision.load(Ordering::Acquire)
    );
    Ok(Html(html.replace("</body>", &script)))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let options = Options::parse();
    let mut previous = timestamps();
    if !options.preview {
        site::build()?;
    }
    let mut port = options
        .port
        .unwrap_or(if options.preview { 5183 } else { 5182 });
    let listener = loop {
        match TcpListener::bind((options.host.as_str(), port)).await {
            Ok(l) => break l,
            Err(e)
                if e.kind() == io::ErrorKind::AddrInUse
                    && !options.strict_port
                    && port < u16::MAX =>
            {
                port += 1
            }
            Err(e) => return Err(e.into()),
        }
    };
    println!("Maple Run Fable at http://{}", listener.local_addr()?);
    if options.preview {
        if !options.directory.join("index.html").is_file() {
            return Err("Build the site before previewing it.".into());
        }
        let app = Router::new().fallback_service(ServeDir::new(options.directory));
        axum::serve(listener, app).await?;
        return Ok(());
    }
    let revision = Arc::new(AtomicU64::new(0));
    let counter = revision.clone();
    std::thread::spawn(move || loop {
        std::thread::sleep(Duration::from_millis(300));
        let current = timestamps();
        if previous != current {
            previous = current;
            match site::build() {
                Ok(()) => {
                    counter.fetch_add(1, Ordering::Release);
                }
                Err(error) => eprintln!("Build failed: {error}"),
            }
        }
    });

    let app =
        Router::new()
            .route("/", get(index))
            .route("/index.html", get(index))
            .route(
                "/__revision",
                get(|State(n): State<Arc<AtomicU64>>| async move {
                    n.load(Ordering::Acquire).to_string()
                }),
            )
            .fallback_service(ServeDir::new("dist"))
            .with_state(revision)
            .layer(axum::middleware::from_fn(check_host));
    axum::serve(listener, app).await?;
    Ok(())
}
