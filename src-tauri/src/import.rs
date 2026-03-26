use rusqlite::Connection;
use std::io;
use std::path::{Path, PathBuf};

/// Supported file extensions for import.
pub const SUPPORTED_EXTENSIONS: &[&str] = &["txt", "md", "docx"];

/// Data extracted from a single file for import.
pub struct FileImportData {
    pub title: String,
    pub body: String,
    pub created_at: Option<String>,
}

/// Read a file and extract title, body, and creation date.
///
/// Supports `.txt`, `.md`, and `.docx`. For text files, title comes from the
/// first `# heading` line or the filename. For `.docx`, text is extracted from
/// the XML inside the archive, and the title is the filename.
pub fn parse_file(path: &Path) -> Result<FileImportData, io::Error> {
    let ext = path
        .extension()
        .map(|e| e.to_string_lossy().to_lowercase())
        .unwrap_or_default();

    let (title, body) = if ext == "docx" {
        let text = extract_docx_text(path)?;
        let title = path
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "Untitled".to_string());
        (title, text)
    } else {
        let raw = std::fs::read_to_string(path)?;
        let first_line_is_heading = raw.lines().next().map_or(false, |l| l.starts_with('#'));

        let title = if first_line_is_heading {
            raw.lines()
                .next()
                .unwrap()
                .trim_start_matches('#')
                .trim()
                .to_string()
        } else {
            path.file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| "Untitled".to_string())
        };

        let body = if first_line_is_heading {
            raw.lines()
                .skip(1)
                .collect::<Vec<_>>()
                .join("\n")
                .trim_start_matches('\n')
                .to_string()
        } else {
            raw
        };

        (title, body)
    };

    let created_at = file_created_at(path);

    Ok(FileImportData {
        title,
        body,
        created_at,
    })
}

/// Extract plain text from a `.docx` file.
///
/// A .docx is a ZIP archive containing `word/document.xml`. Text lives in
/// `<w:t>` elements, and paragraphs are delimited by `<w:p>` elements.
fn extract_docx_text(path: &Path) -> Result<String, io::Error> {
    let file = std::fs::File::open(path)?;
    let mut archive = zip::ZipArchive::new(file)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;

    let mut xml = String::new();
    {
        let mut doc_entry = archive
            .by_name("word/document.xml")
            .map_err(|e| io::Error::new(io::ErrorKind::NotFound, e))?;
        io::Read::read_to_string(&mut doc_entry, &mut xml)?;
    }

    // Split into paragraphs on </w:p>, then extract text from <w:t> tags
    let mut paragraphs: Vec<String> = Vec::new();

    for para_chunk in xml.split("</w:p>") {
        let mut para_text = String::new();
        let mut rest = para_chunk;

        loop {
            // Find opening <w:t> or <w:t ...>
            let start = if let Some(pos) = rest.find("<w:t>") {
                pos + 5
            } else if let Some(pos) = rest.find("<w:t ") {
                // Find the closing > of the opening tag
                match rest[pos..].find('>') {
                    Some(end) => pos + end + 1,
                    None => break,
                }
            } else {
                break;
            };

            rest = &rest[start..];

            // Find closing </w:t>
            if let Some(end) = rest.find("</w:t>") {
                para_text.push_str(&rest[..end]);
                rest = &rest[end + 6..];
            } else {
                break;
            }
        }

        if !para_text.is_empty() {
            paragraphs.push(para_text);
        }
    }

    Ok(paragraphs.join("\n"))
}

/// Get file creation timestamp as an ISO datetime string.
fn file_created_at(path: &Path) -> Option<String> {
    std::fs::metadata(path)
        .ok()
        .and_then(|m| m.created().ok())
        .map(|t| {
            let secs = t
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_secs() as i64;
            let days = secs / 86400;
            let rem = secs % 86400;
            let (y, m, d) = days_to_ymd(days);
            format!(
                "{y:04}-{m:02}-{d:02} {:02}:{:02}:{:02}",
                rem / 3600,
                (rem % 3600) / 60,
                rem % 60
            )
        })
}

/// Check if a file extension is supported for import.
pub fn is_supported_ext(ext: &str) -> bool {
    SUPPORTED_EXTENSIONS.contains(&ext)
}

/// Recursively collect all importable files under `root`, returning each
/// file path paired with its category path derived from the subfolder
/// structure (or `None` for files directly in the root).
pub fn collect_files_from_dir(root: &Path) -> Vec<(PathBuf, Option<String>)> {
    let mut results = Vec::new();
    walk_dir(root, root, &mut results);
    results
}

fn walk_dir(root: &Path, current: &Path, results: &mut Vec<(PathBuf, Option<String>)>) {
    let entries = match std::fs::read_dir(current) {
        Ok(e) => e,
        Err(e) => {
            eprintln!("Cannot read directory {}: {e}", current.display());
            return;
        }
    };

    for entry in entries.flatten() {
        let path = entry.path();

        // Skip hidden files/directories
        if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
            if name.starts_with('.') {
                continue;
            }
        }

        if path.is_dir() {
            // Skip symlinked directories to prevent cycles
            if path
                .symlink_metadata()
                .map(|m| m.file_type().is_symlink())
                .unwrap_or(false)
            {
                continue;
            }
            walk_dir(root, &path, results);
        } else if path.is_file() {
            let ext = path
                .extension()
                .map(|e| e.to_string_lossy().to_lowercase())
                .unwrap_or_default();
            if !is_supported_ext(&ext) {
                continue;
            }

            // Derive category path from subfolder structure
            let category_path = path
                .parent()
                .and_then(|parent| parent.strip_prefix(root).ok())
                .filter(|rel| !rel.as_os_str().is_empty())
                .map(|rel| {
                    rel.components()
                        .map(|c| c.as_os_str().to_string_lossy().to_string())
                        .collect::<Vec<_>>()
                        .join("/")
                });

            results.push((path, category_path));
        }
    }
}

/// Insert a document into the database.
pub fn insert_document(
    conn: &Connection,
    data: &FileImportData,
    category_id: Option<i64>,
    tags_json: &str,
) {
    if let Some(ref ts) = data.created_at {
        conn.execute(
            "INSERT INTO documents (title, body, tags, category_id, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?5)",
            rusqlite::params![data.title, data.body, tags_json, category_id, ts],
        )
        .ok();
    } else {
        conn.execute(
            "INSERT INTO documents (title, body, tags, category_id) VALUES (?1, ?2, ?3, ?4)",
            rusqlite::params![data.title, data.body, tags_json, category_id],
        )
        .ok();
    }
}

/// Convert days since Unix epoch to (year, month, day).
/// Algorithm from <http://howardhinnant.github.io/date_algorithms.html>.
pub fn days_to_ymd(days: i64) -> (i64, i64, i64) {
    let z = days + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = z - era * 146097;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    (y, m, d)
}
