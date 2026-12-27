// Generated from the card store by `just card header`: notes go below the end marker.
//! Cauldron Haze {1}{W/B}
//! Instant
//!
//! Choose any number of target creatures. Each of those creatures gains persist until end of turn.
//! (When it dies, if it had no -1/-1 counters on it, return it to the battlefield under its owner's
//! control with a -1/-1 counter on it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CauldronHaze
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature().range(0, u8::MAX))
        .effect(&modify(
            target(),
            &[Modification::grant(0)],
            Duration::EndOfTurn,
        ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .grants(&[Ability::persist()])
    .card();
