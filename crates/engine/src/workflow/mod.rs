//! Workflow / Automation Graph execution engine.
//!
//! The Workflow Graph is a DAG of readers (timeline clips, audio mix, FX preset), processors
//! (silence detection) and writers (cut / split / apply FX / add clips / markers / batch props)
//! that edits the Timeline once per run. Data model and validation live in the L0 crate
//! `darkworks-workflow-core`; this module wires each node to the engine's own commands.
//!
//! - `value`: runtime values flowing on wires.
//! - `runner`: topological execution inside one `edit_group` (single undo step).
//! - `ops`: readers / processors / writers per node.
//! - `commands`: the `workflow.*` command registry.

pub mod runner;
mod commands;
mod ops;
mod value;

pub use commands::commands;

#[cfg(test)]
mod tests;
