// Generated from the card store by `just card header`: notes go below the end marker.
//! Subspace Anomaly
//! Land
//!
//! {T}: Add {C}.
//! {4}{W}, {T}, Sacrifice this land: Create two 1/1 red Officer creature tokens. Create a tapped
//! Planet land token named New Planet with "{T}: Add one mana of any color."
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static OFFICER: CardDef = Token::OfficerToken.card();
static NEW_PLANET: CardDef = Token::NewPlanet
    .abilities(&[Ability::tap_for_mana(ManaSet::any_color(1))])
    .card();
pub static CARD: CardDef = Printed::SubspaceAnomaly
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(
            mana("{4}{W}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .effect(&sequence(&[
            create_tokens(you(), &OFFICER, 2),
            create_tapped_tokens(you(), &NEW_PLANET, 1),
        ])),
    ])
    .card()
    .creating(&[&OFFICER, &NEW_PLANET]);
