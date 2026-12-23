//! Dependency graph

mod edge;
mod eval;
mod node;

pub(super) use eval::{evaluate, subscribe};
pub(super) use node::{AsNode, Node};
