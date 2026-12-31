// Generated from the card store by `just card header`: notes go below the end marker.
//! Homarid Spawning Bed {U}{U}
//! Enchantment
//!
//! {1}{U}{U}, Sacrifice a blue creature: Create X 1/1 blue Camarid creature tokens, where X is the
//! sacrificed creature's mana value.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Homarid Spawning Bed
static CAMARID: CardDef = Token::CamaridToken.card();

pub static CARD: CardDef = Printed::HomaridSpawningBed
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{U}{U}"),
        &[CostPart::sacrifice(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Colors(Colors::BLUE),
        ]))],
    ))
    .where_x()
    .effect(&create_tokens_arriving(
        you(),
        &CAMARID,
        Amount::ManaValue(Objects::Paid(CostAction::Sacrifice)),
        Arrival::NONE,
    ))])
    .card()
    .creating(&[&CAMARID]);
