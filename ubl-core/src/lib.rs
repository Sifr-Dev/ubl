//! UBL Core — Universal Build Language
//!
//! UBL is a content-addressed, polyglot build system with a formal driver protocol.
//! This crate contains the core build engine: content-addressed store, action graph,
//! build scheduler, filesystem watcher, and driver manager.

pub mod cas;
pub mod cli;
pub mod driver;
pub mod graph;
pub mod scheduler;
pub mod watcher;

pub mod proto {
    include!(concat!(env!("OUT_DIR"), "/ubl.udp.rs"));
}
