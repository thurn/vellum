// Generated from the card store by `just card header`: notes go below the end marker.
//! Ruinous Rampage {1}{R}{R}
//! Sorcery
//!
//! Choose one —
//! • Ruinous Rampage deals 3 damage to each opponent.
//! • Exile all artifacts with mana value 3 or less.
// End of the generated card header.
// Phase draft ef81123c748c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RuinousRampage
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::ONE,
        repeat: false,
        extra: None,
        modes: &[
            Mode::new(
                &Effect::DealDamage {
                    to: Recipients::Players(each_opponent()),
                    amount: Amount::Fixed(3),
                },
                &[],
            ),
            Mode::new(
                &exile(permanents(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    mana_value_at_most(3),
                ]))),
                &[],
            ),
        ],
        spree: false,
    })])
    .card();
