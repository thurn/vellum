// Generated from the card store by `just card header`: notes go below the end marker.
//! Roots of Life {1}{G}{G}
//! Enchantment
//!
//! As this enchantment enters, choose Island or Swamp.
//! Whenever a land of the chosen type an opponent controls becomes tapped, you gain 1 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ISLAND_OR_SWAMP: Filter = Filter::AnyOf(&[
    Filter::Subtype(Subtype::Island),
    Filter::Subtype(Subtype::Swamp),
]);

const LAND_TAPS: Trigger = Trigger::becomes_tapped(vellum_card::Subject::A(Filter::All(&[
    land(),
    Filter::Chosen(ChosenKind::BasicLandType),
    Filter::Whose(&Players::EachOpponent),
])));

pub static CARD: CardDef = Printed::RootsOfLife
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters_among(
            ChosenKind::BasicLandType,
            &ISLAND_OR_SWAMP,
        )),
        Ability::triggered(&LAND_TAPS).effect(&gain_life(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ROOTS: &str = Card::RootsOfLife;

    const ROOTED: Scenario = Scenario::setup()
        .battlefield(
            P0,
            &[Card::Forest, Card::Forest, Card::Forest, Card::Island],
        )
        .hand(P0, &[ROOTS])
        .battlefield(P1, &[Card::Island, Card::Swamp, Card::Mountain])
        .library(P0, &[Card::Island, Card::Island])
        .library(P1, &[Card::Mountain, Card::Mountain]);

    pub const SCENARIOS: &[Scenario] = &[ROOTED
        .titled("each Island an opponent taps gains you 1 life, however it is tapped")
        .interaction(&[Card::IcyManipulator])
        .battlefield(
            P0,
            &[
                Card::Forest,
                Card::Forest,
                Card::Forest,
                Card::Plains,
                Card::IcyManipulator,
            ],
        )
        .actions(&[
            ME.casts(ROOTS),
            Resolve,
            // Island or Swamp, and no other basic land type.
            ME.deciding(DecisionKind::ChooseObject, 2),
            ME.chooses_named("Island"),
            ME.activates(Card::IcyManipulator, 0),
            ME.targets(Card::Island),
            Resolve,
            Resolve,
            ME.life(21),
        ])];
}
