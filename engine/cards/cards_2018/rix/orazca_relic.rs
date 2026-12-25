// Generated from the card store by `just card header`: notes go below the end marker.
//! Orazca Relic {3}
//! Artifact
//!
//! Ascend (If you control ten or more permanents, you get the city's blessing for the rest of the
//! game.)
//! {T}: Add {C}.
//! {T}, Sacrifice this artifact: You gain 3 life and draw a card. Activate only if you have the
//! city's blessing.
// End of the generated card header.
// Provisional (unread 0f3aed6a8007, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrazcaRelic
    .keywords(Keywords::ASCEND)
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(tap_and_sacrifice())
            .only_if(&Condition::Holds(
                Players::You,
                PlayerDesignation::CitysBlessing,
            ))
            .effect(&sequence(&[gain_life(you(), 3), draw(you(), 1)])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::And])])
    .card();
