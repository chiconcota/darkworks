//! Registry of `workflow.*` commands: run / validate / list / save / load / delete workflows.

use std::path::{Path, PathBuf};

use darkworks_workflow_core::{
    WORKFLOW_FILE_EXTENSION, WORKFLOW_FILE_FORMAT, WORKFLOW_SCHEMA_VERSION, WorkflowDoc, WorkflowPreset, builtin_workflow,
    builtin_workflows, sanitize_workflow_filename, validate_workflow,
};
use serde_json::{Value, json};

use crate::commands::{CommandSpec, NamedKeys, always, bad, bool_p, str_p};
use crate::{EngineError, Result, Session};

use super::runner::run_doc;

/// Folder holding the user's `.workflow.json` files under a data dir.
fn workflows_dir(data_dir: &Path) -> PathBuf {
    data_dir.join("Workflows")
}

fn default_workflows_dir() -> Option<PathBuf> {
    crate::autosave::default_data_dir().map(|d| workflows_dir(&d))
}

fn doc_p(p: &Value, cmd: &str) -> Result<WorkflowDoc> {
    let raw = p.get("doc").ok_or_else(|| bad(cmd, "need `doc` (a workflow graph object)"))?;
    serde_json::from_value(raw.clone()).map_err(|e| bad(cmd, format!("invalid workflow doc: {e}")))
}

fn preset_json(preset: &WorkflowPreset) -> Value {
    json!({
        "preset": {
            "format": preset.format,
            "version": preset.version,
            "id": preset.id,
            "name": preset.name,
            "description": preset.description,
            "doc": &preset.doc,
        }
    })
}

/// Load every parseable `.workflow.json` file of a folder as `(file stem, preset)`.
fn user_presets_in(dir: &Path) -> Vec<(String, WorkflowPreset)> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = entries
        .filter_map(std::result::Result::ok)
        .map(|e| e.path())
        .filter(|p| {
            p.is_file()
                && p.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.to_ascii_lowercase().ends_with(WORKFLOW_FILE_EXTENSION))
        })
        .collect();
    files.sort();
    files
        .into_iter()
        .filter_map(|path| {
            let preset = WorkflowPreset::from_file(&path).ok()?;
            let file = path.file_name()?.to_str()?;
            let stem = file
                .strip_suffix(WORKFLOW_FILE_EXTENSION)
                .unwrap_or(file)
                .to_string();
            Some((stem, preset))
        })
        .collect()
}

fn find_user_preset(dir: &Path, query: &str) -> Option<WorkflowPreset> {
    let all = user_presets_in(dir);
    if let Some((_, p)) = all.iter().find(|(_, p)| p.id == query) {
        return Some(p.clone());
    }
    all.into_iter()
        .find(|(stem, p)| p.name.eq_ignore_ascii_case(query) || stem.eq_ignore_ascii_case(query))
        .map(|(_, p)| p)
}

fn run_doc_cmd(s: &mut Session, p: &Value) -> Result<Value> {
    const CMD: &str = "workflow.runDoc";
    let doc = doc_p(p, CMD)?;
    if bool_p(p, "dryRun").unwrap_or(false) {
        let plan = validate_workflow(&doc).map_err(|e| bad(CMD, e.to_string()))?;
        return Ok(json!({ "steps": [], "ran": false, "order": plan.order }));
    }
    run_doc(s, &doc, "Run Workflow")
}

fn run_preset_cmd(s: &mut Session, p: &Value) -> Result<Value> {
    const CMD: &str = "workflow.runPreset";
    let id = str_p(p, "id").filter(|q| !q.trim().is_empty());
    let name = str_p(p, "name").filter(|q| !q.trim().is_empty());
    let query = id
        .or(name)
        .ok_or_else(|| bad(CMD, "need `id` or `name` of a workflow"))?;
    let dir = default_workflows_dir();
    let resolve = |q: &str| builtin_workflow(q).or_else(|| dir.as_deref().and_then(|d| find_user_preset(d, q)));
    let preset = resolve(query)
        .or_else(|| {
            // if both id and name were given, try the other one too
            let other = if id.is_some() { name } else { id };
            other.and_then(&resolve)
        })
        .ok_or_else(|| bad(CMD, format!("unknown workflow `{query}`")))?;
    run_doc(s, &preset.doc, "Run Workflow")
}

fn validate_cmd(_s: &mut Session, p: &Value) -> Result<Value> {
    const CMD: &str = "workflow.validate";
    let doc = doc_p(p, CMD)?;
    match validate_workflow(&doc) {
        Ok(plan) => Ok(json!({ "valid": true, "order": plan.order })),
        Err(e) => Ok(json!({ "valid": false, "order": [], "error": e.to_string() })),
    }
}

fn list_in(dir: Option<&Path>) -> Value {
    let mut out: Vec<Value> = builtin_workflows()
        .iter()
        .map(|w| {
            json!({
                "id": w.id,
                "name": w.name,
                "description": w.description,
                "builtin": true,
                "nodes": w.doc.nodes.len(),
            })
        })
        .collect();
    let mut ids: Vec<String> = out
        .iter()
        .filter_map(|v| v.get("id").and_then(Value::as_str).map(str::to_string))
        .collect();
    if let Some(dir) = dir {
        for (stem, preset) in user_presets_in(dir) {
            let id = if preset.id.is_empty() { stem } else { preset.id };
            if ids.contains(&id) {
                continue;
            }
            ids.push(id.clone());
            out.push(json!({
                "id": id,
                "name": preset.name,
                "description": preset.description,
                "builtin": false,
                "nodes": preset.doc.nodes.len(),
            }));
        }
    }
    json!({ "workflows": out })
}

fn list_cmd(_s: &mut Session, _p: &Value) -> Result<Value> {
    let dir = default_workflows_dir();
    Ok(list_in(dir.as_deref()))
}

/// Save a workflow file; `path` overrides the default `<dir>/<slug>.workflow.json` location.
fn save_impl(dir: Option<&Path>, p: &Value) -> Result<Value> {
    const CMD: &str = "workflow.save";
    let name = str_p(p, "name")
        .filter(|n| !n.trim().is_empty())
        .ok_or_else(|| bad(CMD, "need `name`"))?
        .to_string();
    let doc = doc_p(p, CMD)?;
    let description = str_p(p, "description").unwrap_or("").to_string();
    let file = sanitize_workflow_filename(&name);
    let stem = file.strip_suffix(WORKFLOW_FILE_EXTENSION).unwrap_or(&file).to_string();
    let id = str_p(p, "id")
        .filter(|i| !i.trim().is_empty())
        .map(str::to_string)
        .unwrap_or(stem);
    let path = match str_p(p, "path").filter(|s| !s.trim().is_empty()) {
        Some(raw) => PathBuf::from(raw),
        None => {
            let dir = dir.ok_or_else(|| EngineError::Other("no data directory for user workflows".into()))?;
            dir.join(&file)
        }
    };
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)
            .map_err(|e| EngineError::Other(format!("cannot create {}: {e}", parent.display())))?;
    }
    let preset = WorkflowPreset {
        format: WORKFLOW_FILE_FORMAT.to_string(),
        version: WORKFLOW_SCHEMA_VERSION,
        id: id.clone(),
        name,
        description,
        doc,
    };
    std::fs::write(&path, preset.to_json_pretty())
        .map_err(|e| EngineError::Other(format!("cannot write {}: {e}", path.display())))?;
    Ok(json!({ "id": id, "path": path.display().to_string() }))
}

fn save_cmd(_s: &mut Session, p: &Value) -> Result<Value> {
    let dir = default_workflows_dir();
    save_impl(dir.as_deref(), p)
}

fn load_impl(dir: Option<&Path>, p: &Value) -> Result<Value> {
    const CMD: &str = "workflow.load";
    if let Some(path) = str_p(p, "path").filter(|s| !s.trim().is_empty()) {
        let preset = WorkflowPreset::from_file(Path::new(path)).map_err(|e| bad(CMD, e.to_string()))?;
        return Ok(preset_json(&preset));
    }
    let id = str_p(p, "id").filter(|q| !q.trim().is_empty());
    let name = str_p(p, "name").filter(|q| !q.trim().is_empty());
    let query = id
        .or(name)
        .ok_or_else(|| bad(CMD, "need `id`, `name` or `path`"))?;
    let resolve = |q: &str| builtin_workflow(q).or_else(|| dir.and_then(|d| find_user_preset(d, q)));
    let preset = resolve(query)
        .or_else(|| {
            let other = if id.is_some() { name } else { id };
            other.and_then(&resolve)
        })
        .ok_or_else(|| bad(CMD, format!("unknown workflow `{query}`")))?;
    Ok(preset_json(&preset))
}

fn load_cmd(_s: &mut Session, p: &Value) -> Result<Value> {
    let dir = default_workflows_dir();
    load_impl(dir.as_deref(), p)
}

fn delete_impl(dir: Option<&Path>, id: &str) -> Result<Value> {
    const CMD: &str = "workflow.delete";
    let query = id.trim();
    if query.is_empty() {
        return Err(bad(CMD, "need `id`"));
    }
    if builtin_workflow(query).is_some() {
        return Err(bad(CMD, format!("cannot delete builtin workflow `{query}`")));
    }
    let Some(dir) = dir else {
        return Ok(json!({ "deleted": false }));
    };
    let found = user_presets_in(dir).into_iter().find(|(stem, p)| {
        p.id == query || p.name.eq_ignore_ascii_case(query) || stem.eq_ignore_ascii_case(query)
    });
    let Some((stem, _)) = found else {
        return Ok(json!({ "deleted": false }));
    };
    let path = dir.join(format!("{stem}{WORKFLOW_FILE_EXTENSION}"));
    let removed = std::fs::remove_file(&path).is_ok();
    Ok(json!({ "deleted": removed }))
}

fn delete_cmd(_s: &mut Session, p: &Value) -> Result<Value> {
    let id = str_p(p, "id").ok_or_else(|| bad("workflow.delete", "need `id`"))?;
    let dir = default_workflows_dir();
    delete_impl(dir.as_deref(), id)
}

/// Test-facing helpers that take an explicit Workflows folder instead of the data dir.
#[cfg(test)]
pub(crate) fn save_in(dir: &Path, p: &Value) -> Result<Value> {
    save_impl(Some(dir), p)
}

#[cfg(test)]
pub(crate) fn load_in(dir: &Path, p: &Value) -> Result<Value> {
    load_impl(Some(dir), p)
}

#[cfg(test)]
pub(crate) fn list_in_dir(dir: &Path) -> Value {
    list_in(Some(dir))
}

#[cfg(test)]
pub(crate) fn delete_in(dir: &Path, id: &str) -> Result<Value> {
    delete_impl(Some(dir), id)
}

pub fn commands() -> Vec<CommandSpec> {
    vec![
        CommandSpec {
            id: "workflow.runDoc",
            label: "Run Workflow Graph",
            menu: &[],
            shortcut: None,
            params: r#"{"doc":object,"dryRun":bool?}"#,
            enabled: always,
            run: run_doc_cmd,
            journal: true,
            named: NamedKeys::NONE,
        },
        CommandSpec {
            id: "workflow.runPreset",
            label: "Run Workflow Preset",
            menu: &[],
            shortcut: None,
            params: r#"{"id":str?,"name":str?}"#,
            enabled: always,
            run: run_preset_cmd,
            journal: true,
            named: NamedKeys::NONE,
        },
        CommandSpec {
            id: "workflow.validate",
            label: "Validate Workflow Graph",
            menu: &[],
            shortcut: None,
            params: r#"{"doc":object}"#,
            enabled: always,
            run: validate_cmd,
            journal: false,
            named: NamedKeys::NONE,
        },
        CommandSpec {
            id: "workflow.list",
            label: "List Workflows",
            menu: &[],
            shortcut: None,
            params: r#"{}"#,
            enabled: always,
            run: list_cmd,
            journal: false,
            named: NamedKeys::NONE,
        },
        CommandSpec {
            id: "workflow.save",
            label: "Save Workflow",
            menu: &[],
            shortcut: None,
            params: r#"{"name":str,"id":str?,"description":str?,"doc":object,"path":str?}"#,
            enabled: always,
            run: save_cmd,
            journal: true,
            named: NamedKeys::NONE,
        },
        CommandSpec {
            id: "workflow.load",
            label: "Load Workflow",
            menu: &[],
            shortcut: None,
            params: r#"{"id":str?,"name":str?,"path":str?}"#,
            enabled: always,
            run: load_cmd,
            journal: false,
            named: NamedKeys::NONE,
        },
        CommandSpec {
            id: "workflow.delete",
            label: "Delete Workflow",
            menu: &[],
            shortcut: None,
            params: r#"{"id":str}"#,
            enabled: always,
            run: delete_cmd,
            journal: true,
            named: NamedKeys::NONE,
        },
    ]
}
