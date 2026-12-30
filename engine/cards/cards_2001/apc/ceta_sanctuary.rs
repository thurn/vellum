// Generated from the card store by `just card header`: notes go below the end marker.
//! Ceta Sanctuary {2}{U}
//! Enchantment
//!
//! At the beginning of your upkeep, if you control a red or green permanent, draw a card, then
//! discard a card. If you control a red permanent and a green permanent, instead draw two cards,
//! then discard a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CetaSanctuary
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .only_if(&exists(&permanents(Filter::All(&[
                Filter::Colors(Colors::RED.union(Colors::GREEN)),
                Filter::Whose(&Players::You),
            ]))))
            .effect(&if_else(
                Condition::All(&[
                    exists(&permanents(Filter::All(&[
                        Filter::Colors(Colors::RED),
                        Filter::Whose(&Players::You),
                    ]))),
                    exists(&permanents(Filter::All(&[
                        Filter::Colors(Colors::GREEN),
                        Filter::Whose(&Players::You),
                    ]))),
                ]),
                &sequence(&[draw(you(), 2), discard(you(), 1)]),
                &sequence(&[draw(you(), 1), discard(you(), 1)]),
            )),
    ])
    .flavor_words(&[FlavorWord::instead_if(0, "")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
