// Generated from the card store by `just card header`: notes go below the end marker.
//! Flurry of Wings {G}{W}{U}
//! Instant
//!
//! Create X 1/1 white Bird Soldier creature tokens with flying, where X is the number of attacking
//! creatures.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Flurry of Wings
static BIRD_SOLDIER: CardDef = Token::BirdSoldierToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::FlurryOfWings
    .abilities(&[Ability::spell().where_x().effect(&create_tokens_arriving(
        you(),
        &BIRD_SOLDIER,
        Amount::Count(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Attacking,
        ]))),
        Arrival::NONE,
    ))])
    .card()
    .creating(&[&BIRD_SOLDIER]);
