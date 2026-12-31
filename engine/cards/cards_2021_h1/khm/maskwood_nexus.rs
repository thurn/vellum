// Generated from the card store by `just card header`: notes go below the end marker.
//! Maskwood Nexus {4}
//! Artifact
//!
//! Creatures you control are every creature type. The same is true for creature spells you control
//! and creature cards you own that aren't on the battlefield.
//! {3}, {T}: Create a 2/2 blue Shapeshifter creature token with changeling. (It is every creature
//! type.)
// End of the generated card header.
// Provisional (unread 933b764de05a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Maskwood Nexus
static SHAPESHIFTER: CardDef = Token::ShapeshifterToken
    .keywords(Keywords::CHANGELING)
    .card();

pub static CARD: CardDef = Printed::MaskwoodNexus
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Everywhere(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::AddEveryCreatureType],
        }),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP])).effect(&create_tokens(
            you(),
            &SHAPESHIFTER,
            1,
        )),
    ])
    .card()
    .creating(&[&SHAPESHIFTER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("jade orb counts a monk that maskwood nexus makes a dragon")
                .interaction(&["Jade Orb of Dragonkind", "Pinnacle Monk"])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(
                    P0,
                    &[
                        "Maskwood Nexus",
                        "Forest",
                        "Forest",
                        "Mountain",
                        "Mountain",
                        "Jade Orb of Dragonkind",
                    ],
                )
                .hand(P0, &["Pinnacle Monk"])
                .library(P0, &["Island"; 20])
                .library(P1, &["Island"; 20])
                .actions(&[
                    Action::cast(P0, "Pinnacle Monk"),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::EndOfCombat,
                    },
                    Action::assert(Assertion::Tapped {
                        player: P0,
                        card: "Jade Orb of Dragonkind",
                        count: 1,
                    }),
                    Action::assert(Assertion::Counters {
                        player: P0,
                        card: "Pinnacle Monk",
                        kind: CounterKind::PlusOne,
                        count: 1,
                    }),
                ]),
        ];
}
