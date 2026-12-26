// Generated from the card store by `just card header`: notes go below the end marker.
//! Bard Class {R}{G}
//! Enchantment — Class
//!
//! (Gain the next level as a sorcery to add its ability.)
//! Legendary creatures you control enter with an additional +1/+1 counter on them.
//! {R}{G}: Level 2
//! Legendary spells you cast cost {R}{G} less to cast. This effect reduces only the amount of
//! colored mana you pay.
//! {3}{R}{G}: Level 3
//! Whenever you cast a legendary spell, exile the top two cards of your library. You may play them
//! this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LEGENDARY: Filter = Filter::Supertypes(Supertypes::LEGENDARY);

pub static CARD: CardDef = Printed::BardClass
    .abilities(&[
        Ability::replacing(&Replacement::others_enter_with_counters(
            &Filter::All(&[
                LEGENDARY,
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]),
            CounterKind::PlusOne,
            &Amount::Fixed(1),
        )),
        Ability::level(2, Cost::mana(mana("{R}{G}"))),
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            LEGENDARY,
            SpellCost::LessColoredMana(&mana("{R}{G}")),
        ))
        .at_class_level(2),
        Ability::level(3, Cost::mana(mana("{3}{R}{G}"))),
        Ability::triggered(&Trigger::casts(Players::You, LEGENDARY))
            .at_class_level(3)
            .effect(&sequence(&[
                exile(top_of_library(&you(), 2)),
                permit_cast(
                    you(),
                    those(),
                    Duration::EndOfTurn,
                    CastTerms::PLAIN.played().worded_this_turn(),
                ),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BARD: &str = Card::BardClass;
    /// A legendary 6/5 for {3}{R}{G}{G} with no abilities.
    const JERRARD: &str = Card::JerrardOfTheClosedFist;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "Bard Class takes {R}{G} from a legendary spell and none of its generic mana",
        )
        .interaction(&[JERRARD])
        .battlefield(
            P0,
            &[
                BARD,
                Card::Mountain,
                Card::Forest,
                Card::Forest,
                Card::Forest,
                Card::Forest,
                Card::Forest,
                Card::Forest,
            ],
        )
        .hand(P0, &[JERRARD])
        .actions(&[
            ME.activates(BARD, 1),
            Resolve,
            ME.casts(JERRARD),
            // {3}{G} of the six Forests, one of which paid for the level.
            ME.tapped(Card::Forest, 5),
            Resolve,
            ME.pt(JERRARD, 7, 6),
        ]),
        Scenario::new("Two Bard Classes at level 2 leave only the generic mana")
            .interaction(&[JERRARD])
            .battlefield(
                P0,
                &[
                    BARD,
                    BARD,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Forest,
                    Card::Forest,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[JERRARD])
            .actions(&[
                ME.activates(BARD, 1),
                Resolve,
                ME.activates(BARD, 1),
                Resolve,
                // {3}: the two Classes take away {R}{G}{G}, and a second {R} takes nothing.
                ME.casts(JERRARD),
                ME.tapped(Card::Island, 3),
                Resolve,
                ME.pt(JERRARD, 8, 7),
            ]),
        Scenario::new("Bard Class at level 3 lets you play the two cards it exiles")
            .interaction(&[JERRARD])
            .battlefield(
                P0,
                &[
                    BARD,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .hand(P0, &[JERRARD])
            .library(P0, &[Card::Island, Card::Plains, Card::Swamp])
            .actions(&[
                ME.activates(BARD, 1),
                Resolve,
                ME.activates(BARD, 3),
                Resolve,
                ME.casts(JERRARD),
                Resolve,
                ME.has_cards(Zone::Exile, 2),
                Resolve,
                ME.plays(Card::Island),
                ME.controls(Card::Island, 1),
            ]),
    ];
}
