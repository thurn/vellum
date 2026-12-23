// Generated from the card store by `just card header`: notes go below the end marker.
//! Blitzball {3}
//! Artifact
//!
//! {T}: Add one mana of any color.
//! GOOOOAAAALLL! — {T}, Sacrifice this artifact: Draw two cards. Activate only if an opponent was
//! dealt combat damage by a legendary creature this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Blitzball
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::activated(tap_and_sacrifice())
            .only_if(&Condition::DealtCombatDamageBy {
                players: each_opponent(),
                sources: &Filter::All(&[creature(), Filter::Supertypes(Supertypes::LEGENDARY)]),
            })
            .effect(&draw(you(), 2)),
    ])
    .card();
