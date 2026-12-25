// Generated from the card store by `just card header`: notes go below the end marker.
//! Orim's Prayer {1}{W}{W}
//! Enchantment
//!
//! Whenever one or more creatures attack you, you gain 1 life for each attacking creature.
// End of the generated card header.
// Provisional (unread 82e6b5fea942, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrimsPrayer
    .abilities(&[Ability::triggered(
        &const { Trigger::attack_with(Players::EachPlayer, Filter::Any, Declared::ANY.at_you()) },
    )
    .effect(&Effect::GainLife {
        player: you(),
        amount: Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Attacking,
        ]))),
    })])
    .card();
