// Generated from the card store by `just card header`: notes go below the end marker.
//! Strength of Solidarity {G}
//! Sorcery
//!
//! Choose target creature you control. Put a +1/+1 counter on it for each creature in your party.
//! (Your party consists of up to one each of Cleric, Rogue, Warrior, and Wizard.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StrengthOfSolidarity
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&Effect::AddCounters {
            objects: target(),
            kind: CounterKind::PlusOne,
            count: Amount::Party(Players::You),
        })])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
