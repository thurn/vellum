// Generated from the card store by `just card header`: notes go below the end marker.
//! Sicarian Infiltrator {2}{U}
//! Artifact Creature — Human Soldier, 1/2
//!
//! Flash
//! Squad {2} (As an additional cost to cast this spell, you may pay {2} any number of times. When
//! this creature enters, create that many tokens that are copies of it.)
//! Benediction of the Omnissiah — When this creature enters, draw a card.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SicarianInfiltrator
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::SQUAD, when_enters(&draw(you(), 1))])
    .flavor_words(&[FlavorWord::new(1, "Benediction of the Omnissiah")])
    .casting(&[CastingOption::squad(mana("{2}"))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const INFILTRATOR: &str = Card::SicarianInfiltrator;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Sicarian Infiltrator with squad paid twice makes two copies that each draw",
    )
    .battlefield(P0, &[Card::Island; 7])
    .hand(P0, &[INFILTRATOR])
    .library(
        P0,
        &[Card::Island, Card::Island, Card::Island, Card::Island],
    )
    .actions(&[
        ME.casts(INFILTRATOR),
        ME.answers(DecisionKind::Mode, Pick::Number { n: 2 }),
        Resolve,
        Action::order_trigger(P0, INFILTRATOR, 0),
        Resolve,
        Resolve,
        Resolve,
        Resolve,
        ME.controls(INFILTRATOR, 3),
        ME.has_cards(Zone::Hand, 3),
    ])];
}
