// Generated from the card store by `just card header`: notes go below the end marker.
//! Concerted Defense {U}
//! Instant
//!
//! Counter target noncreature spell unless its controller pays {1} plus an additional {1} for each
//! creature in your party. (Your party consists of up to one each of Cleric, Rogue, Warrior, and
//! Wizard.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ConcertedDefense
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Not(&Filter::Types(Types::CREATURE)),
        ))
        .effect(&unless(
            &counter(target()),
            its_controller(),
            Cost::part(&CostPart::GenericFor(&Amount::Plus(
                1,
                &Amount::Party(Players::You),
            ))),
        ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DEFENSE: &str = Card::ConcertedDefense;
    const SPELL: &str = Card::Divination;
    /// Store-complete vanilla creatures of one party type each.
    const PARTY: &[&str] = &[
        Card::Island,
        Card::KeepersOfTheFaith,
        Card::TritonShorethief,
        Card::TolarianScholar,
        Card::CanyonMinotaur,
    ];

    const FULL: &[&str] = &[
        SPELL,
        Card::KeepersOfTheFaith,
        Card::TritonShorethief,
        Card::TolarianScholar,
        Card::CanyonMinotaur,
    ];

    const fn defending(name: &'static str) -> Scenario {
        Scenario::new(name)
            .hand(P0, &[SPELL])
            .hand(P1, &[DEFENSE])
            .library(P0, &[Card::Plains, Card::Plains])
    }

    pub const SCENARIOS: &[Scenario] = &[
        defending("With no party the controller pays {1}")
            .interaction(&[SPELL])
            .battlefield(P0, &[Card::Island; 4])
            .battlefield(P1, &[Card::Island])
            .actions(&[
                ME.casts(SPELL),
                THEM.casts(DEFENSE),
                Resolve,
                ME.yes(),
                ME.tapped(Card::Island, 4),
                Resolve,
                ME.has(Zone::Hand, Card::Plains, 2),
            ]),
        defending("A full party makes the controller pay {5}")
            .interaction(FULL)
            .battlefield(P0, &[Card::Island; 8])
            .battlefield(P1, PARTY)
            .actions(&[
                ME.casts(SPELL),
                THEM.casts(DEFENSE),
                Resolve,
                ME.yes(),
                ME.tapped(Card::Island, 8),
                Resolve,
                ME.has(Zone::Hand, Card::Plains, 2),
            ]),
        defending("A controller with only {4} left can't pay for a full party")
            .interaction(FULL)
            .battlefield(P0, &[Card::Island; 7])
            .battlefield(P1, PARTY)
            .actions(&[
                ME.casts(SPELL),
                THEM.casts(DEFENSE),
                ME.has(Zone::Graveyard, SPELL, 1),
                ME.has(Zone::Hand, Card::Plains, 0),
            ]),
    ];
}
