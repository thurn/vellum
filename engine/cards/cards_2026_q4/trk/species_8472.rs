// Generated from the card store by `just card header`: notes go below the end marker.
//! Species 8472 {4}{G}{G}
//! Creature — Insect Beast, 7/5
//!
//! Strange new worlds — When this creature enters, you gain life equal to the number of differently
//! named lands you control.
//! This creature can't be blocked by artifact creatures.
//! This creature can't be the target of abilities from artifact sources your opponents control.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Species8472
    .abilities(&[
        when_enters(&Effect::GainLife {
            player: you(),
            amount: Amount::Distinct(
                Quality::Name,
                &permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                ])),
            ),
        }),
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::Matching(&Filter::Types(Types::ARTIFACT)),
        )),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CantBeTargetedByOpponentsAbilities {
                objects: Objects::This,
                sources: Filter::Types(Types::ARTIFACT),
            },
            when: When::Never,
        }),
    ])
    .flavor_words(&[FlavorWord::new(0, "Strange new worlds")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPECIES: &str = Card::Species8472;
    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("An opponent's artifact can't aim at it")
            .interaction(&[Card::IcyManipulator])
            .battlefield(P0, &[Card::IcyManipulator, Card::Plains])
            .battlefield(P1, &[SPECIES, Prop::Vanilla])
            .actions(&[
                ME.activates(Card::IcyManipulator, 0),
                // The artifact itself, the land and the other creature.
                ME.deciding(DecisionKind::Target, 3),
                ME.targets(Prop::Vanilla),
                Resolve,
                THEM.tapped(Prop::Vanilla, 1),
            ]),
        Scenario::new("Your own artifact can aim at it")
            .interaction(&[Card::IcyManipulator])
            .battlefield(P0, &[SPECIES, Card::IcyManipulator, Card::Plains])
            .actions(&[
                ME.activates(Card::IcyManipulator, 0),
                ME.targets(SPECIES),
                Resolve,
                ME.tapped(SPECIES, 1),
            ]),
        Scenario::new("An opponent's creature can aim at it")
            .interaction(&[Card::MasterDecoy])
            .battlefield(P0, &[Card::MasterDecoy, Card::Plains])
            .battlefield(P1, &[SPECIES])
            .actions(&[
                ME.activates(Card::MasterDecoy, 0),
                ME.targets(SPECIES),
                Resolve,
                THEM.tapped(SPECIES, 1),
            ]),
    ];
}
