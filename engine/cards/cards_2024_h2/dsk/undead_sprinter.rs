// Generated from the card store by `just card header`: notes go below the end marker.
//! Undead Sprinter {B}{R}
//! Creature — Zombie, 2/2
//!
//! Trample, haste
//! You may cast this card from your graveyard if a non-Zombie creature died this turn. If you do,
//! this creature enters with a +1/+1 counter on it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static NON_ZOMBIE_CREATURE: Filter =
    Filter::All(&[creature(), Filter::Not(&Filter::Subtype(Subtype::Zombie))]);

pub static CARD: CardDef = Printed::UndeadSprinter
    .keywords(Keywords::TRAMPLE.union(Keywords::HASTE))
    .casting(&[CastingOption::FromGraveyard {
        only_if: Some(&Condition::Compare(
            Amount::Tally(
                Players::EachPlayer,
                Tally::ZoneMoves(ZoneMoves::died(&NON_ZOMBIE_CREATURE)),
                Span::ThisTurn,
            ),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        parts: &[],
        enters_with: Some(CounterKind::PlusOne),
    }])
    .card();
