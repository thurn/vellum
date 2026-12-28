// Generated from the card store by `just card header`: notes go below the end marker.
//! Crown of Convergence {2}
//! Artifact
//!
//! Play with the top card of your library revealed.
//! As long as the top card of your library is a creature card, creatures you control that share a
//! color with that card get +1/+1.
//! {G}{W}: Put the top card of your library on the bottom of your library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The top card of your library is a creature card."
const TOP_CARD_IS_A_CREATURE: Condition = Condition::CardIs(
    top_of_library(&Players::You, 1),
    Filter::Types(Types::CREATURE),
);

pub static CARD: CardDef = Printed::CrownOfConvergence
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::TOP_CARD_REVEALED),
            when: When::AsUsual,
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                yours(),
                shares_color_with_library_top(),
            ])),
            condition: Some(TOP_CARD_IS_A_CREATURE),
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::activated(Cost::mana(mana("{G}{W}"))).effect(&put_into_library(
            top_of_library(&Players::You, 1),
            LibraryPosition::Bottom,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CROWN: &str = Card::CrownOfConvergence;

    pub const SCENARIOS: &[Scenario] = &[
        // Two shared colors give one bonus, and one shared color is enough. A creature of another
        // color, a colorless one and an opponent's get none. A colorless creature card on top then
        // gives nobody a bonus, as the ruling of 2005-10-01 says.
        Scenario::new("Crown of Convergence raises creatures that share a color with the top card")
            .battlefield(
                P0,
                &[
                    CROWN,
                    Prop::GreenWhiteCreature,
                    Prop::GreenCreature,
                    Prop::Vanilla,
                    Prop::ColorlessCreature,
                    Card::Forest,
                    Card::Plains,
                    Card::Forest,
                    Card::Plains,
                ],
            )
            .battlefield(P1, &[Prop::GreenCreature])
            .library(
                P0,
                &[
                    Prop::GreenWhiteCreature,
                    Prop::ColorlessCreature,
                    Prop::GreenCreature,
                    Card::Island,
                ],
            )
            .actions(&[
                ME.pt(Prop::GreenWhiteCreature, 4, 4),
                ME.pt(Prop::GreenCreature, 3, 3),
                ME.pt(Prop::Vanilla, 2, 1),
                ME.pt(Prop::ColorlessCreature, 0, 2),
                THEM.pt(Prop::GreenCreature, 2, 2),
                ME.activates(CROWN, 2),
                Resolve,
                ME.pt(Prop::GreenWhiteCreature, 3, 3),
                ME.pt(Prop::GreenCreature, 2, 2),
                ME.pt(Prop::ColorlessCreature, 0, 2),
                ME.activates(CROWN, 2),
                Resolve,
                ME.pt(Prop::GreenWhiteCreature, 4, 4),
                ME.pt(Prop::GreenCreature, 3, 3),
            ]),
        // A white sorcery on top is no creature card.
        Scenario::new("Crown of Convergence gives nothing while the top card is no creature")
            .battlefield(P0, &[CROWN, Prop::GreenWhiteCreature])
            .library(P0, &[Prop::Sorcery, Card::Island])
            .actions(&[ME.pt(Prop::GreenWhiteCreature, 3, 3)]),
    ];
}
