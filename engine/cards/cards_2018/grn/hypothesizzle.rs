// Generated from the card store by `just card header`: notes go below the end marker.
//! Hypothesizzle {3}{U}{R}
//! Instant
//!
//! Draw two cards. Then you may discard a nonland card. When you do, Hypothesizzle deals 4 damage
//! to target creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::Hypothesizzle
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            draw(you(), 2),
            may_choose(
                you(),
                cards_in(Zone::Hand, &Players::You, nonland()),
                Prompt::new(Purpose::Discard).most(1),
            ),
            discard_cards(those()),
            reflexive(Condition::Did, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            }),
    ])
    .card();
