// Generated from the card store by `just card header`: notes go below the end marker.
//! Commissar Severina Raine {1}{W}{B}
//! Legendary Creature — Human Soldier, 2/2
//!
//! Leading from the Front — Whenever Commissar Severina Raine attacks, each opponent loses X life,
//! where X is the number of other attacking creatures.
//! Summary Execution — {2}, Sacrifice another creature: You gain 2 life and draw a card.
// End of the generated card header.
// Provisional (unread a749f96f3465, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CommissarSeverinaRaine
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .where_x()
            .effect(&Effect::LoseLife {
                player: each_opponent(),
                amount: Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Attacking,
                ])))),
            }),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::sacrifice_another(Filter::Types(Types::CREATURE))],
        ))
        .effect(&sequence(&[gain_life(you(), 2), draw(you(), 1)])),
    ])
    .flavor_words(&[
        FlavorWord::new(0, "Leading from the Front"),
        FlavorWord::new(1, "Summary Execution"),
    ])
    .card();
