// Generated from the card store by `just card header`: notes go below the end marker.
//! Overgrown Battlement {1}{G}
//! Creature — Wall, 0/4
//!
//! Defender
//! {T}: Add {G} for each creature you control with defender.
// End of the generated card header.
// Provisional (unread a7c622140424, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OvergrownBattlement
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::mana_of(
        Cost::TAP,
        &[Term::counted(
            ManaColor::Green,
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Keywords(Keywords::DEFENDER),
            ]))),
        )],
    )])
    .card();
