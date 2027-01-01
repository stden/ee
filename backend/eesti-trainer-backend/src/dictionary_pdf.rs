use super::{
    SELECT_COLORS, SELECT_EXERCISES, SELECT_GRADATION, SELECT_THEMES, SELECT_THEME_WORDS,
    SELECT_VERBS,
};
use actix_web::{
    get,
    http::{header, StatusCode},
    web, HttpResponse,
};
use deadpool_postgres::Pool;
use serde::Deserialize;
use std::{error::Error, io, process::Stdio, time::Duration};
use tokio::{
    fs,
    process::Command,
    sync::{Mutex, RwLock, Semaphore},
    time::timeout,
};

const TEMPLATE: &str = include_str!("../data/dictionary.typ");
const DATABASE_TIMEOUT: Duration = Duration::from_secs(5);
const RENDER_TIMEOUT: Duration = Duration::from_secs(20);
static RENDER_SLOTS: Semaphore = Semaphore::const_new(2);
static BUILD_LOCK: Mutex<()> = Mutex::const_new(());
static PDF_CACHE: RwLock<Option<CachedPdf>> = RwLock::const_new(None);

struct CachedPdf {
    snapshot: String,
    pdf: Vec<u8>,
}

#[derive(Deserialize)]
pub(crate) struct Download {
    download: Option<String>,
}

async fn dictionary_snapshot(pool: &Pool) -> Result<String, Box<dyn Error + Send + Sync>> {
    let sections = [
        ("exercises", SELECT_EXERCISES),
        ("colors", SELECT_COLORS),
        ("verbs", SELECT_VERBS),
        ("gradation", SELECT_GRADATION),
        ("b1_themes", SELECT_THEMES),
        ("b1_words", SELECT_THEME_WORDS),
    ];
    let sections = sections.map(|(name, select)| {
        format!("'{name}', (SELECT coalesce(json_agg(entry ORDER BY entry.id), '[]'::json) FROM ({select}) AS entry)")
    });
    // Один SELECT читает весь словарь из одного снимка PostgreSQL.
    let query = format!("SELECT json_build_object({})::text", sections.join(", "));
    let client = pool.get().await?;
    Ok(client.query_one(&query, &[]).await?.get(0))
}

async fn render_pdf(snapshot: &str) -> io::Result<Vec<u8>> {
    let workspace = tempfile::tempdir()?;
    let directory = workspace.path();
    fs::write(directory.join("dictionary.typ"), TEMPLATE).await?;
    fs::write(directory.join("dictionary.json"), snapshot).await?;

    let typst = std::env::var_os("EESTI_TYPST_BIN").unwrap_or_else(|| "typst".into());
    let mut cmd = Command::new(typst);
    cmd.args([
        "compile",
        "--root",
        ".",
        "--jobs",
        "2",
        "dictionary.typ",
        "dictionary.pdf",
    ])
    .current_dir(directory)
    .env_clear()
    .stdin(Stdio::null())
    .stdout(Stdio::null())
    .stderr(Stdio::null())
    .kill_on_drop(true);
    for key in ["PATH", "HOME", "TMPDIR", "LANG", "LC_ALL"] {
        if let Some(value) = std::env::var_os(key) {
            cmd.env(key, value);
        }
    }
    let mut child = cmd.spawn()?;

    let status = match timeout(RENDER_TIMEOUT, child.wait()).await {
        Ok(result) => result?,
        Err(_) => {
            let _ = child.kill().await;
            let _ = child.wait().await;
            return Err(io::Error::new(io::ErrorKind::TimedOut, "Typst"));
        }
    };
    if !status.success() {
        return Err(io::Error::other(format!("Typst: {status}")));
    }
    let pdf = fs::read(directory.join("dictionary.pdf")).await?;
    if !pdf.starts_with(b"%PDF-") {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "Typst"));
    }
    Ok(pdf)
}

fn pdf_error(status: StatusCode, message: &'static str) -> HttpResponse {
    HttpResponse::build(status)
        .insert_header((header::CACHE_CONTROL, "no-store"))
        .body(message)
}

fn pdf_response(pdf: Vec<u8>, download: bool) -> HttpResponse {
    let disposition = if download {
        "attachment; filename=\"eesti-sonastik.pdf\""
    } else {
        "inline; filename=\"eesti-sonastik.pdf\""
    };
    HttpResponse::Ok()
        .insert_header((header::CACHE_CONTROL, "no-store"))
        .insert_header((header::CONTENT_DISPOSITION, disposition))
        .content_type("application/pdf")
        .body(pdf)
}

#[get("/dictionary.pdf")]
pub(crate) async fn get_dictionary_pdf(
    pool: web::Data<Pool>,
    query: web::Query<Download>,
) -> HttpResponse {
    let Ok(Ok(snapshot)) = timeout(DATABASE_TIMEOUT, dictionary_snapshot(&pool)).await else {
        return pdf_error(StatusCode::SERVICE_UNAVAILABLE, "Dictionary is unavailable");
    };
    let download = query.download.as_deref() == Some("1");
    if let Some(pdf) = PDF_CACHE
        .read()
        .await
        .as_ref()
        .filter(|cached| cached.snapshot == snapshot)
        .map(|cached| cached.pdf.clone())
    {
        return pdf_response(pdf, download);
    }

    let Ok(_slot) = RENDER_SLOTS.try_acquire() else {
        return HttpResponse::ServiceUnavailable()
            .insert_header((header::CACHE_CONTROL, "no-store"))
            .insert_header((header::RETRY_AFTER, "5"))
            .body("PDF generation is busy");
    };
    let _build = BUILD_LOCK.lock().await;
    if let Some(pdf) = PDF_CACHE
        .read()
        .await
        .as_ref()
        .filter(|cached| cached.snapshot == snapshot)
        .map(|cached| cached.pdf.clone())
    {
        return pdf_response(pdf, download);
    }

    let pdf = match render_pdf(&snapshot).await {
        Ok(pdf) => pdf,
        Err(error) if error.kind() == io::ErrorKind::TimedOut => {
            return pdf_error(StatusCode::GATEWAY_TIMEOUT, "PDF generation timed out");
        }
        Err(error) => {
            eprintln!("Dictionary PDF generation failed: {error}");
            return pdf_error(StatusCode::INTERNAL_SERVER_ERROR, "PDF generation failed");
        }
    };
    *PDF_CACHE.write().await = Some(CachedPdf {
        snapshot,
        pdf: pdf.clone(),
    });

    pdf_response(pdf, download)
}
