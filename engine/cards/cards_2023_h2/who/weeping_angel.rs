// Generated from the card store by `just card header`: notes go below the end marker.
//! Weeping Angel {1}{U}{B}
//! Artifact Creature — Alien Angel, 2/2
//!
//! Flash
//! First strike, vigilance
//! Whenever an opponent casts a creature spell, this creature isn't a creature until end of turn.
//! If this creature would deal combat damage to a creature, prevent that damage and that creature's
//! owner shuffles it into their library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WeepingAngel
    .keywords(
        Keywords::FIRST_STRIKE
            .union(Keywords::FLASH)
            .union(Keywords::VIGILANCE),
    )
    .abilities(&[
        Ability::triggered(&Trigger::casts(
            Players::EachOpponent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&modify(
            this(),
            &[Modification::RemoveTypes(Types::CREATURE)],
            Duration::EndOfTurn,
        )),
        Ability::replacing(&Replacement::prevents_damage_to_shuffle(&DamageMatch {
            source: Filter::OneOf(&Objects::This),
            to: Some(Recipients::Permanents(permanents(creature()))),
            combat: Some(true),
        })),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Weeping Angel shuffles away an indestructible Impervious Greatwurm")
                .interaction(&[Card::ImperviousGreatwurm])
                .seed(0)
                .at(1, P0, TurnStep::Upkeep)
                .battlefield(P0, &[Card::WeepingAngel])
                .library(P0, &[Card::Island; 20])
                .battlefield(P1, &["Impervious Greatwurm"])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::choose(P0, DecisionKind::Attacker, Card::WeepingAngel),
                    Action::choose(P1, DecisionKind::Blocker, "Impervious Greatwurm"),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::End,
                    },
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Library,
                        card: Some("Impervious Greatwurm"),
                        count: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P1,
                        card: "Impervious Greatwurm",
                        count: 0,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::WeepingAngel,
                        count: 1,
                    }),
                ]),
        ];
}
