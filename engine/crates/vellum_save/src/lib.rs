//! What a saved game records: each answer by what it does ([`save`]), the board as each turn
//! begins ([`checkpoint`]), and how a replay may be dealt or asked differently to find a
//! dependence on order ([`perturb`]).
//!
//! These modules depend on the engine and the wire types, not on the session's threads, views or
//! files, so they are a crate of their own, which `vellum_session` re-exports at the same paths.
//! The champion benchmark starts from checkpoints and records its answers, and links this crate
//! rather than the session: every instruction count compiled the session, the views and the rules
//! text to use these two types.

pub mod checkpoint;
pub mod json;
pub mod perturb;
pub mod save;
