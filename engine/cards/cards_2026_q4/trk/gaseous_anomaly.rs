// Generated from the card store by `just card header`: notes go below the end marker.
//! Gaseous Anomaly
//! Land
//!
//! {T}: Add {C}.
//! {5}{U}, {T}, Sacrifice this land: Draw two cards. Create a tapped Planet land token named New
//! Planet with "{T}: Add one mana of any color."
// End of the generated card header.
// Provisional (unread 023d5a41e33b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Gaseous Anomaly
static NEW_PLANET: CardDef = Token::NewPlanet
    .abilities(&[Ability::tap_for_mana(ManaSet::any_color(1))])
    .card();

pub static CARD: CardDef = Printed::GaseousAnomaly
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(
            mana("{5}{U}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&sequence(&[
            draw(you(), 2),
            create_tapped_tokens(you(), &NEW_PLANET, 1),
        ])),
    ])
    .card()
    .creating(&[&NEW_PLANET]);
