// Generated from the card store by `just card header`: notes go below the end marker.
//! Deafening Clarion {1}{R}{W}
//! Sorcery
//!
//! Choose one or both —
//! • Deafening Clarion deals 3 damage to each creature.
//! • Creatures you control gain lifelink until end of turn.
// End of the generated card header.
// Provisional (unread 6f576248956a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeafeningClarion
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::range(1, 2),
        &[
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
    ))])
    .card();
