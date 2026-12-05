//! Zapis/odczyt projektu (JSON), eksport raportów (Markdown/CSV) i modelu 3D (STL).

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc::{self, Receiver, TryRecvError};
use std::time::Instant;

use pvm_core::{DesignInput, DesignReport, report};

/// Nazwa pliku z nazwy projektu: małe litery, cyfry i `_`.
pub fn slug(name: &str) -> String {
    let s: String = name
        .chars()
        .map(|c| match c {
            'ą' => 'a',
            'ć' => 'c',
            'ę' => 'e',
            'ł' => 'l',
            'ń' => 'n',
            'ó' => 'o',
            'ś' => 's',
            'ź' | 'ż' => 'z',
            c if c.is_ascii_alphanumeric() => c.to_ascii_lowercase(),
            _ => '_',
        })
        .collect();
    let mut out = String::new();
    for part in s.split('_').filter(|p| !p.is_empty()) {
        if !out.is_empty() {
            out.push('_');
        }
        out.push_str(part);
    }
    if out.is_empty() { "projekt".into() } else { out }
}

/// Katalog główny repozytorium (tam leży `cad/build.sh`).
pub fn project_root() -> Option<PathBuf> {
    let candidates = [
        std::env::current_dir().ok(),
        Some(PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../.."))),
    ];
    candidates
        .into_iter()
        .flatten()
        .find(|p| p.join("cad/build.sh").is_file())
        .and_then(|p| p.canonicalize().ok())
}

fn default_dir() -> PathBuf {
    project_root().map_or_else(|| PathBuf::from("."), |r| r.join("eksport"))
}

// ---------------------------------------------------------------- dialogi

pub fn ask_save(title: &str, file_name: &str, filter: (&str, &str)) -> Option<PathBuf> {
    let dir = default_dir();
    let _ = std::fs::create_dir_all(&dir);
    rfd::FileDialog::new()
        .set_title(title)
        .set_directory(dir)
        .set_file_name(file_name)
        .add_filter(filter.0, &[filter.1])
        .save_file()
}

pub fn ask_open_project() -> Option<PathBuf> {
    rfd::FileDialog::new()
        .set_title("Otwórz projekt PVM")
        .set_directory(default_dir())
        .add_filter("Projekt PVM (JSON)", &["json"])
        .pick_file()
}

// ---------------------------------------------------------------- pliki

pub fn save_project(path: &Path, input: &DesignInput) -> Result<(), String> {
    let json = serde_json::to_string_pretty(input).map_err(|e| e.to_string())?;
    std::fs::write(path, json).map_err(|e| format!("{}: {e}", path.display()))
}

pub fn load_project(path: &Path) -> Result<DesignInput, String> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    serde_json::from_str(&text).map_err(|e| format!("niepoprawny plik projektu: {e}"))
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ReportKind {
    Markdown,
    BomCsv,
    DfmCsv,
}

impl ReportKind {
    pub fn label(self) -> &'static str {
        match self {
            ReportKind::Markdown => "Raport (Markdown)",
            ReportKind::BomCsv => "BOM (CSV)",
            ReportKind::DfmCsv => "Tabela DFM (CSV)",
        }
    }
    pub fn suggested(self, name: &str) -> String {
        match self {
            ReportKind::Markdown => format!("{}_raport.md", slug(name)),
            ReportKind::BomCsv => format!("{}_bom.csv", slug(name)),
            ReportKind::DfmCsv => format!("{}_dfm.csv", slug(name)),
        }
    }
    pub fn filter(self) -> (&'static str, &'static str) {
        match self {
            ReportKind::Markdown => ("Markdown", "md"),
            ReportKind::BomCsv | ReportKind::DfmCsv => ("CSV", "csv"),
        }
    }
    pub fn render(self, r: &DesignReport) -> String {
        match self {
            ReportKind::Markdown => report::markdown(r),
            ReportKind::BomCsv => report::bom_csv(r),
            ReportKind::DfmCsv => report::dfm_csv(r),
        }
    }
}

pub fn save_report(path: &Path, kind: ReportKind, r: &DesignReport) -> Result<(), String> {
    std::fs::write(path, kind.render(r)).map_err(|e| format!("{}: {e}", path.display()))
}

/// Otwiera katalog w menedżerze plików systemu.
pub fn open_folder(path: &Path) -> Result<(), String> {
    let cmd = if cfg!(target_os = "macos") {
        "open"
    } else if cfg!(target_os = "windows") {
        "explorer"
    } else {
        "xdg-open"
    };
    Command::new(cmd).arg(path).spawn().map(|_| ()).map_err(|e| format!("{cmd}: {e}"))
}

// ---------------------------------------------------------------- STL w tle

pub struct StlJob {
    pub name: String,
    pub out_dir: PathBuf,
    pub started: Instant,
    rx: Receiver<Result<String, String>>,
}

pub enum JobPoll {
    Running,
    Done(Result<String, String>),
}

impl StlJob {
    /// Zapisuje bieżący projekt jako JSON i uruchamia `cad/build.sh` w osobnym wątku.
    pub fn start(input: &DesignInput) -> Result<Self, String> {
        let root = project_root().ok_or("nie znaleziono cad/build.sh — uruchom program z katalogu projektu")?;
        let name = slug(&input.name);
        let proj_dir = root.join("cad/projects");
        std::fs::create_dir_all(&proj_dir).map_err(|e| e.to_string())?;
        let json = proj_dir.join(format!("{name}.json"));
        save_project(&json, input)?;
        let out_dir = root.join("cad/build").join(&name);
        let (tx, rx) = mpsc::channel();
        let script = root.join("cad/build.sh");
        let job_name = name.clone();
        std::thread::spawn(move || {
            let res = Command::new("bash")
                .arg(&script)
                .arg(&json)
                .arg(&job_name)
                .current_dir(&root)
                .output()
                .map_err(|e| format!("nie można uruchomić build.sh: {e}"))
                .and_then(|o| {
                    let stdout = String::from_utf8_lossy(&o.stdout).into_owned();
                    if o.status.success() {
                        Ok(stdout)
                    } else {
                        let stderr = String::from_utf8_lossy(&o.stderr);
                        Err(format!("{stdout}\n{stderr}").trim().to_string())
                    }
                });
            let _ = tx.send(res);
        });
        Ok(Self { name, out_dir, started: Instant::now(), rx })
    }

    pub fn poll(&self) -> JobPoll {
        match self.rx.try_recv() {
            Ok(r) => JobPoll::Done(r),
            Err(TryRecvError::Empty) => JobPoll::Running,
            Err(TryRecvError::Disconnected) => JobPoll::Done(Err("wątek eksportu przerwany".into())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::slug;

    #[test]
    fn slug_polish_and_symbols() {
        assert_eq!(slug("STANDARD Ø40 (zwiad.pdf, wariant 2)"), "standard_40_zwiad_pdf_wariant_2");
        assert_eq!(slug("Mój silnik — łopatkowy"), "moj_silnik_lopatkowy");
        assert_eq!(slug("  "), "projekt");
    }
}
