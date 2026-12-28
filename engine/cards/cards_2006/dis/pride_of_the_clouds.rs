// Generated from the card store by `just card header`: notes go below the end marker.
//! Pride of the Clouds {W}{U}
//! Creature — Elemental Cat, 1/1
//!
//! Flying
//! This creature gets +1/+1 for each other creature on the battlefield with flying.
//! Forecast — {2}{W}{U}, Reveal this creature from your hand: Create a 1/1 white and blue Bird
//! creature token with flying. (Activate only during your upkeep and only once each turn.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BIRD: CardDef = Token::BirdTokenWu.keywords(Keywords::FLYING).card();

static OTHER_FLIERS: Amount = Amount::Count(&Objects::Other(&permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Keywords(Keywords::FLYING),
]))));

pub static CARD: CardDef = Printed::PrideOfTheClouds
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::plus_pt_by(&OTHER_FLIERS, &OTHER_FLIERS)],
        }),
        Ability::activated(Cost::of(
            mana("{2}{W}{U}"),
            &[CostPart::This(CostAction::Reveal)],
        ))
        .in_hand()
        .once_each_turn()
        .during_your_upkeep()
        .effect(&create_tokens(you(), &BIRD, 1)),
    ])
    .card()
    .creating(&[&BIRD]);
