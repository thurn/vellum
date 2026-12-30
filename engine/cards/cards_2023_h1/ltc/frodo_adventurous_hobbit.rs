// Generated from the card store by `just card header`: notes go below the end marker.
//! Frodo, Adventurous Hobbit {W}{B}
//! Legendary Creature — Halfling Scout, 1/3
//!
//! Partner with Sam, Loyal Attendant
//! Vigilance
//! Whenever Frodo attacks, if you gained 3 or more life this turn, the Ring tempts you. Then if
//! Frodo is your Ring-bearer and the Ring has tempted you two or more times this game, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FrodoAdventurousHobbit
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::commander_keyword(CommanderKeyword::PartnerWith("Sam, Loyal Attendant")),
        partner_with_trigger(&may(
            target_player(),
            &partner_with_search("Sam, Loyal Attendant"),
        )),
        whenever_attacks(&sequence(&[
            ring_tempts(you()),
            if_then(
                Condition::All(&[
                    Condition::Is(this(), Filter::RingBearer(&Players::You)),
                    Condition::RingTempted {
                        players: Players::You,
                        at_least: 2,
                    },
                ]),
                &draw(you(), 1),
            ),
        ]))
        .only_if(&Condition::Compare(
            Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(3),
        )),
    ])
    .card()
    .creating(&crate::designations::RING_LEVELS);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
