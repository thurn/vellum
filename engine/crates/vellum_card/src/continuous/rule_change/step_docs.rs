//! Documentation for the rule changes about what happens in a step ([`super::Governed`]).
//!
//! # `UntapDuringUntapStepOf`
//!
//! Untapping in other players' untap steps.
//!
//! "Untap this artifact during each other player's untap step.": the permanents untap in the untap
//! step of each of these players, together with that player's own permanents (see CR 502.3): "Then
//! they untap them all simultaneously." It is no choice, and an effect that keeps a permanent
//! tapped during its controller's untap step says nothing of another player's. Made with
//! [`crate::When::AsUsual`] for "you", whom `players` is read for. Bender's Waterskin says it of
//! itself.
//!
//! # `DrawDuringDrawStepOf`
//!
//! "You draw a card during each opponent's draw step.": the player draws one card in the draw
//! step of each of these players, right after that player's own draw and before anyone receives
//! priority. It is no triggered ability, as the ruling on the emblem of Teferi, Who Slows the
//! Sunset says, so nothing goes on the stack ([CR 504.1]): "First, the active player draws a
//! card. This turn-based action doesn't use the stack." Each object that says it makes a draw of
//! its own. Made with [`crate::When::AsUsual`] for "you", whom the players are read for.
//!
//! [CR 504.1]: https://yawgatog.com/resources/magic-rules/#R5041
//!
//! # `UntapOnlyChosenType`
//!
//! "Each player chooses [a type] during their untap step".
//!
//! "Each player chooses [one of these types] during their untap step. That player can untap only
//! permanents of the chosen type this step." Each permanent that says it asks its own question
//! before anything untaps ([CR 502.3]), and a permanent untaps only if it has every type chosen.
//! Made with [`crate::When::AsUsual`]. Storage Matrix.
//!
//! [CR 502.3]: https://yawgatog.com/resources/magic-rules/#R5023
//!
//! # `CastSpells`
//!
//! Casting the spells a filter accepts, read of each spell's own characteristics.
//!
//! # `SpellCap`
//!
//! Each affected player may cast at most `limit` matching spells per turn.
//!
//! # `TakeStep`
//!
//! Taking a named step. With [`When::Never`], each affected player skips that step.
//!
//! # `TakePhase`
//!
//! Taking any phase of this kind: with [`When::Never`], each affected player skips them all.
//!
//! # `UntapInUntapStep`
//!
//! Untapping these permanents, or a [`Group`], during their controller's untap step.
//!
//! # `UntapAtMost`
//!
//! "Players can't untap more than [limit] matching permanents during their untap steps" (see CR
//! 502.3).
#[cfg(doc)]
use super::{Group, When};
