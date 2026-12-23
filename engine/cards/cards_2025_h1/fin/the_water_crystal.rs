// Generated from the card store by `just card header`: notes go below the end marker.
//! The Water Crystal {2}{U}{U}
//! Legendary Artifact
//!
//! Blue spells you cast cost {1} less to cast.
//! If an opponent would mill one or more cards, they mill that many cards plus four instead.
//! {4}{U}{U}, {T}: Each opponent mills cards equal to the number of cards in your hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheWaterCrystal
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Colors(Colors::BLUE),
            SpellCost::Less(1),
        )),
        Ability::replacing(&Replacement::mills_plus(Players::EachOpponent, 4)),
        Ability::activated(Cost::of(mana("{4}{U}{U}"), &[CostPart::TAP])).effect(&Effect::Mill {
            player: Players::EachOpponent,
            count: Amount::Count(&hand_of(&Players::You)),
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // The count is the cards in the hand of the ability's controller: two, and four more.
        Scenario::new("The Water Crystal's own ability mills four more too")
            .battlefield(
                P0,
                &[
                    Card::TheWaterCrystal,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[Prop::Vanilla, Prop::Vanilla])
            .library(P1, &[Card::Island; 10])
            .actions(&[
                ME.activates(Card::TheWaterCrystal, 2),
                Resolve,
                THEM.has(Zone::Graveyard, Card::Island, 6),
                THEM.has_cards(Zone::Library, 4),
            ]),
    ];
}
