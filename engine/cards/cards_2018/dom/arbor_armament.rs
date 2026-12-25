// Generated from the card store by `just card header`: notes go below the end marker.
//! Arbor Armament {G}
//! Instant
//!
//! Put a +1/+1 counter on target creature. That creature gains reach until end of turn. (It can
//! block creatures with flying.)
// End of the generated card header.
// Provisional (unread c83d2e3a39fe, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArborArmament
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 1),
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::REACH)],
                Duration::EndOfTurn,
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();
