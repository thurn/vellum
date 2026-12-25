// Generated from the card store by `just card header`: notes go below the end marker.
//! Spatial Anomaly
//! Land
//!
//! {T}: Add {C}.
//! {4}{R}, {T}, Sacrifice this land: It deals 2 damage to target creature. Create a tapped Planet
//! land token named New Planet with "{T}: Add one mana of any color."
// End of the generated card header.
// Provisional (unread 5e3c388cd860, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Spatial Anomaly
static NEW_PLANET: CardDef = Token::NewPlanet
    .abilities(&[Ability::tap_for_mana(ManaSet::any_color(1))])
    .card();

pub static CARD: CardDef = Printed::SpatialAnomaly
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(
            mana("{4}{R}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(2),
            },
            create_tapped_tokens(you(), &NEW_PLANET, 1),
        ])),
    ])
    .wordings(&[Wording::of(1)
        .joined(&[Join::Stop])
        .refers(&[(1, Reference::It)])])
    .card()
    .creating(&[&NEW_PLANET]);
