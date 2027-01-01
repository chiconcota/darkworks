use std::env;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

fn collect_workflow_files(
    dir: &Path,
    root: &Path,
    out: &mut Vec<(String, PathBuf)>,
) -> std::io::Result<()> {
    println!("cargo:rerun-if-changed={}", dir.display());
    let mut entries: Vec<_> = fs::read_dir(dir)?.collect::<Result<Vec<_>, _>>()?;
    entries.sort_by_key(|e| e.path());

    for entry in entries {
        let path = entry.path();
        if path.is_dir() {
            collect_workflow_files(&path, root, out)?;
        } else if path.is_file() {
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if name.ends_with(".workflow.json") {
                println!("cargo:rerun-if-changed={}", path.display());
                let rel = path
                    .strip_prefix(root)
                    .map_err(std::io::Error::other)?
                    .to_string_lossy()
                    .replace('\\', "/");
                out.push((rel, path));
            }
        }
    }
    Ok(())
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR")?);
    let workflows_root = manifest_dir
        .join("../..")
        .join("assets/workflows")
        .canonicalize()?;

    let mut files = Vec::new();
    collect_workflow_files(&workflows_root, &workflows_root, &mut files)?;
    files.sort_by(|a, b| a.0.cmp(&b.0));

    let out_dir = PathBuf::from(env::var("OUT_DIR")?);
    let dest = out_dir.join("embedded_workflows.rs");
    let mut out = fs::File::create(&dest)?;

    writeln!(out, "pub static EMBEDDED_WORKFLOWS: &[(&str, &str)] = &[")?;
    for (rel, abs) in &files {
        writeln!(
            out,
            "    ({rel:?}, include_str!({:?})),",
            abs.to_string_lossy()
        )?;
    }
    writeln!(out, "];")?;
    Ok(())
}

fn main() {
    if let Err(err) = run() {
        eprintln!("workflow-core build.rs error: {err}");
        std::process::exit(1);
    }
}
