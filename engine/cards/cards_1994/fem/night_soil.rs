// Generated from the card store by `just card header`: notes go below the end marker.
//! Night Soil {G}{G}
//! Enchantment
//!
//! {1}, Exile two creature cards from a single graveyard: Create a 1/1 green Saproling creature
//! token.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Selesnya Evangel
static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = Printed::NightSoil
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[CostPart::exile_from_one_graveyard(
            Filter::Types(Types::CREATURE),
            2,
        )],
    ))
    .effect(&create_tokens(you(), &SAPROLING, 1))])
    .card()
    .creating(&[&SAPROLING]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SOIL: &str = Card::NightSoil;
    const BEARS: &str = Card::GrizzlyBears;
    const GIANT: &str = Card::HillGiant;
    const ELVES: &str = Prop::Vanilla;
    const DRAKE: &str = Card::WindDrake;
    const SAPROLINGS: &str = "Saproling Token";

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Night Soil exiles two creature cards from the other player's graveyard")
            .battlefield(P0, &[SOIL, Card::Forest])
            .graveyard(P0, &[ELVES])
            .graveyard(P1, &[BEARS, GIANT])
            .actions(&[
                ME.activates(SOIL, 0),
                ME.picks(BEARS),
                Resolve,
                ME.controls(SAPROLINGS, 1),
                THEM.has(Zone::Exile, BEARS, 1),
                THEM.has(Zone::Exile, GIANT, 1),
                ME.has(Zone::Graveyard, ELVES, 1),
            ]),
        Scenario::new("Night Soil takes both cards from the graveyard of the first one picked")
            .battlefield(P0, &[SOIL, Card::Forest])
            .graveyard(P0, &[ELVES, DRAKE])
            .graveyard(P1, &[BEARS, GIANT])
            .actions(&[
                ME.activates(SOIL, 0),
                ME.picks(GIANT),
                Resolve,
                THEM.has(Zone::Exile, BEARS, 1),
                THEM.has(Zone::Exile, GIANT, 1),
                ME.has(Zone::Graveyard, ELVES, 1),
                ME.has(Zone::Graveyard, DRAKE, 1),
                ME.controls(SAPROLINGS, 1),
            ]),
    ];
}
