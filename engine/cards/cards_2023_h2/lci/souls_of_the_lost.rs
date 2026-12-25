// Generated from the card store by `just card header`: notes go below the end marker.
//! Souls of the Lost {1}{B}
//! Creature — Spirit, */*+1
//!
//! As an additional cost to cast this spell, discard a card or sacrifice a permanent.
//! Fathomless descent — Souls of the Lost's power is equal to the number of permanent cards in your
//! graveyard and its toughness is equal to that number plus 1.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const PERMANENT_CARDS: Amount = Amount::Count(&cards_in(
    Zone::Graveyard,
    &Players::You,
    Filter::Types(Types::PERMANENT),
));

pub static CARD: CardDef = Printed::SoulsOfTheLost
    .additional_cost(&[CostPart::OneOf(&[
        Cost::part(&CostPart::discard(Filter::Any)),
        Cost::part(&CostPart::sacrifice(Filter::Any)),
    ])])
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(&PERMANENT_CARDS, &Amount::Plus(1, &PERMANENT_CARDS))],
    })])
    .flavor_words(&[FlavorWord::new(0, "Fathomless descent")])
    .card();
