// Generated from the card store by `just card header`: notes go below the end marker.
//! Planetarium of Wan Shi Tong {6}
//! Legendary Artifact
//!
//! {1}, {T}: Scry 2.
//! Whenever you scry or surveil, look at the top card of your library. You may cast that card
//! without paying its mana cost. Do this only once each turn. (Look at the card after you scry or
//! surveil.)
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

const TOP: Objects = top_of_library(&Players::You, 1);

pub static CARD: CardDef = Printed::PlanetariumOfWanShiTong
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP])).effect(&scry(you(), 2)),
        Ability::triggered(&Trigger::scries_or_surveils(Players::You))
            .effect(&sequence(&[
                look_at(you(), TOP),
                may_cast_free(you(), those()),
            ]))
            .do_only_once_each_turn(),
    ])
    .card();
