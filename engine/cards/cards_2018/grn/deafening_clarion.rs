// Generated from the card store by `just card header`: notes go below the end marker.
//! Deafening Clarion {1}{R}{W}
//! Sorcery
//!
//! Choose one or both —
//! • Deafening Clarion deals 3 damage to each creature.
//! • Creatures you control gain lifelink until end of turn.
// End of the generated card header.
// Phase draft d812367844fc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeafeningClarion
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::range(1, 2),
        repeat: false,
        extra: None,
        modes: &[
            Mode::new(
                &Effect::DealDamage {
                    to: Recipients::Permanents(permanents(Filter::Types(Types::CREATURE))),
                    amount: Amount::Fixed(3),
                },
                &[],
            ),
            Mode::new(
                &modify(
                    permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ])),
                    &[Modification::AddKeywords(Keywords::LIFELINK)],
                    Duration::EndOfTurn,
                ),
                &[],
            ),
        ],
        spree: false,
    })])
    .card();
