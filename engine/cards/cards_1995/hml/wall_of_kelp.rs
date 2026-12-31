// Generated from the card store by `just card header`: notes go below the end marker.
//! Wall of Kelp {U}{U}
//! Creature — Plant Wall, 0/3
//!
//! Defender (This creature can't attack.)
//! {U}{U}, {T}: Create a 0/1 blue Plant Wall creature token with defender named Kelp.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static KELP: CardDef = unprinted_token(
    "Kelp",
    Supertypes::NONE,
    Types::CREATURE,
    Subtypes::of(&[Subtype::Plant, Subtype::Wall]),
    Colors::BLUE,
    Some((0, 1)),
)
.keywords(Keywords::DEFENDER)
.card();

pub static CARD: CardDef = Printed::WallOfKelp
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::activated(Cost::of(mana("{U}{U}"), &[CostPart::TAP])).effect(&create_tokens(
            you(),
            &KELP,
            1,
        )),
    ])
    .card()
    .creating(&[&KELP]);
