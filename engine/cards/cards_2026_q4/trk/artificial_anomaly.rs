// Generated from the card store by `just card header`: notes go below the end marker.
//! Artificial Anomaly
//! Land
//!
//! {T}: Add {C}.
//! {3}{B}, {T}, Sacrifice this land: Each opponent loses 2 life and you gain 2 life. Create a
//! tapped Planet land token named New Planet with "{T}: Add one mana of any color."
// End of the generated card header.
// Provisional (unread 6b32da75f60c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Artificial Anomaly
static NEW_PLANET: CardDef = Token::NewPlanet
    .abilities(&[Ability::tap_for_mana(ManaSet::any_color(1))])
    .card();

pub static CARD: CardDef = Printed::ArtificialAnomaly
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(
            mana("{3}{B}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .joined(&[vellum_card::Join::And, vellum_card::Join::Stop])
        .effect(&sequence(&[
            lose_life(each_opponent(), 2),
            gain_life(you(), 2),
            create_tapped_tokens(you(), &NEW_PLANET, 1),
        ])),
    ])
    .card()
    .creating(&[&NEW_PLANET]);
