// Generated from the card store by `just card header`: notes go below the end marker.
//! Realmwalker {2}{G}
//! Creature — Shapeshifter, 2/3
//!
//! Changeling (This card is every creature type.)
//! As this creature enters, choose a creature type.
//! You may look at the top card of your library any time.
//! You may cast creature spells of the chosen type from the top of your library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Realmwalker
    .keywords(Keywords::CHANGELING)
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CreatureType)),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::LOOK_AT_TOP_OF_LIBRARY),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastFromLibraryTop {
                spells: Filter::All(&[creature(), Filter::Chosen(ChosenKind::CreatureType)]),
                pay_life: false,
            },
            when: When::AsUsual,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // Maskwood Nexus makes a creature card in a library every creature type.
        Scenario::new("a card that an effect gives the chosen type can be cast from the library")
            .interaction(&[Card::MaskwoodNexus])
            .battlefield(
                P0,
                &[
                    Card::MaskwoodNexus,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .hand(P0, &[Card::Realmwalker])
            .library(P0, &[Prop::GreenCreature])
            .actions(&[
                ME.casts(Card::Realmwalker),
                Resolve,
                ME.chooses_named("Another creature type"),
                ME.casts(Prop::GreenCreature),
                Resolve,
                ME.controls(Prop::GreenCreature, 1),
            ]),
    ];
}
