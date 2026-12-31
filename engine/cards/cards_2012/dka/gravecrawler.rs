// Generated from the card store by `just card header`: notes go below the end marker.
//! Gravecrawler {B}
//! Creature — Zombie, 2/1
//!
//! This creature can't block.
//! You may cast this card from your graveyard as long as you control a Zombie.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Gravecrawler
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
        Ability::cast_self_from(Zone::Graveyard).only_if(&Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Zombie),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Gravecrawler may be cast from the graveyard while you control a Zombie")
                .interaction(&[Card::BlackCat])
                .seed(0)
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(P0, &[Card::BlackCat, Card::Swamp])
                .graveyard(P0, &[Card::Gravecrawler])
                .library(P0, &[Card::Island; 20])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::cast(P0, Card::Gravecrawler),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::BeginningOfCombat,
                    },
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::Gravecrawler,
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: None,
                        count: 0,
                    }),
                ]),
        ];
}
