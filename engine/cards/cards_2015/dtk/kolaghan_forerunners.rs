// Generated from the card store by `just card header`: notes go below the end marker.
//! Kolaghan Forerunners {2}{R}
//! Creature — Human Berserker, */3
//!
//! Trample
//! Kolaghan Forerunners's power is equal to the number of creatures you control.
//! Dash {2}{R} (You may cast this spell for its dash cost. If you do, it gains haste, and it's
//! returned from the battlefield to its owner's hand at the beginning of the next end step.)
// End of the generated card header.
// Phase draft 5f8759ec2fdd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KolaghanForerunners
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[power_is(&Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))))],
        }),
        Ability::dash(),
    ])
    .casting(&[CastingOption::Dash(mana("{2}{R}"))])
    .card();
