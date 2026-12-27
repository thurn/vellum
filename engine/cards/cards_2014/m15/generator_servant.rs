// Generated from the card store by `just card header`: notes go below the end marker.
//! Generator Servant {1}{R}
//! Creature — Elemental, 2/1
//!
//! {T}, Sacrifice this creature: Add {C}{C}. If any of that mana is spent on a creature spell, it
//! gains haste until end of turn. (That creature can attack and {T} as soon as it comes under your
//! control.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GeneratorServant
    .abilities(&[
        Ability::mana(tap_and_sacrifice(), ManaSet::of(ManaColor::Colorless, 2)).spent_only(
            &ManaRestriction {
                cast: Filter::Any,
                from: ZoneSet::ALL,
                also: AlsoPays::Everything,
                rider: Some(Rider::Gains {
                    spells: creature(),
                    modifications: &[Modification::AddKeywords(Keywords::HASTE)],
                    duration: Duration::EndOfTurn,
                }),
            },
        ),
    ])
    .card();
