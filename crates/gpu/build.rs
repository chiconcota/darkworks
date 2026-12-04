use std::env;
use std::fs;
use std::io::Write;
use std::path::PathBuf;

fn sanitize_stem(stem: &str) -> String {
    stem.chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '_' { c } else { '_' })
        .collect()
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR")?);
    let src_dir = manifest_dir.join("src");
    let group_dir = src_dir.join("node_fx");
    let main_wgsl = src_dir.join("node_fx.wgsl");
    let common_wgsl = group_dir.join("common.wgsl");

    println!("cargo:rerun-if-changed={}", group_dir.display());
    println!("cargo:rerun-if-changed={}", main_wgsl.display());
    println!("cargo:rerun-if-changed={}", common_wgsl.display());

    let mut group_files: Vec<(String, PathBuf)> = Vec::new();
    let mut entries: Vec<_> = fs::read_dir(&group_dir)?.collect::<Result<Vec<_>, _>>()?;
    entries.sort_by_key(|e| e.path());

    for entry in entries {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if !name.ends_with(".wgsl") || name == "common.wgsl" {
            continue;
        }
        let stem = name.trim_end_matches(".wgsl").to_string();
        println!("cargo:rerun-if-changed={}", path.display());
        group_files.push((stem, path));
    }

    let out_dir = PathBuf::from(env::var("OUT_DIR")?);
    let dest = out_dir.join("node_fx_merged.wgsl");
    let mut out = fs::File::create(&dest)?;

    writeln!(out, "// Tự động ghép bởi crates/gpu/build.rs — không sửa trực tiếp file này.")?;
    writeln!(out, "{}", fs::read_to_string(&common_wgsl)?)?;

    for (_, path) in &group_files {
        writeln!(out)?;
        writeln!(out, "{}", fs::read_to_string(path)?)?;
    }

    writeln!(out)?;
    writeln!(out, "fn dispatch_node_fx_groups(op: u32, p: vec2<i32>, pc: vec2<f32>) -> vec4<f32> {{")?;
    for (stem, _) in &group_files {
        let fn_name = format!("eval_node_{}_op", sanitize_stem(stem));
        writeln!(out, "    let res_{stem} = {fn_name}(op, p, pc);", stem = sanitize_stem(stem))?;
        writeln!(out, "    if res_{stem}.handled {{ return res_{stem}.color; }}", stem = sanitize_stem(stem))?;
    }
    writeln!(out, "    return ld(p);")?;
    writeln!(out, "}}")?;
    writeln!(out)?;
    writeln!(out, "{}", fs::read_to_string(&main_wgsl)?)?;
    Ok(())
}

fn main() {
    if let Err(err) = run() {
        eprintln!("filmcraft-gpu build.rs error: {err}");
        std::process::exit(1);
    }
}
