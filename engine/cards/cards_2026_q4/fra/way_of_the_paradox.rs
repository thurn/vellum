// Generated from the card store by `just card header`: notes go below the end marker.
//! Way of the Paradox {2}{G}
//! Legendary Enchantment
//!
//! When Way of the Paradox enters, empower Jace 5. (Put five loyalty counters on a Jace token you
//! control. If you don't control one, first create a blue Jace planeswalker token with "[−1]:
//! Surveil 1" and "[−3]: Draw a card.")
//! Whenever you activate a loyalty ability, you gain 1 life. You may play an additional land this
//! turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WayOfTheParadox
    .abilities(&[
        when_enters(&empower_jace(Amount::Fixed(5))),
        Ability::triggered(&Trigger::activates_loyalty(Players::You, Filter::Any)).effect(
            &sequence(&[
                gain_life(you(), 1),
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::ExtraLandPlays(1),
                        when: When::AsUsual,
                    },
                    Duration::EndOfTurn,
                ),
            ]),
        ),
    ])
    .card()
    .creating(&[&JACE_TOKEN]);
