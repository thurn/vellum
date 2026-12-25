// Generated from the card store by `just card header`: notes go below the end marker.
//! Battlefield Promotion {1}{W}
//! Instant
//!
//! Put a +1/+1 counter on target creature. That creature gains first strike until end of turn. You
//! gain 2 life. (A creature with first strike deals combat damage before creatures without first
//! strike.)
// End of the generated card header.
// Provisional (unread 48e9866870d1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BattlefieldPromotion
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 1),
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
                Duration::EndOfTurn,
            ),
            gain_life(you(), 2),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();
