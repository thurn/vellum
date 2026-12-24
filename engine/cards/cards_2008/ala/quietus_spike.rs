// Generated from the card store by `just card header`: notes go below the end marker.
//! Quietus Spike {3}
//! Artifact — Equipment
//!
//! Equipped creature has deathtouch.
//! Whenever equipped creature deals combat damage to a player, that player loses half their life,
//! rounded up.
//! Equip {3}
// End of the generated card header.
// Provisional (unread dfda5a07ff73, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::QuietusSpike
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
        }),
        Ability::triggered(&Trigger::deals_damage(
            Subject::AttachedTo,
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&Effect::LoseLife {
            player: that_player(),
            amount: Amount::Half {
                of: &Amount::Life(that_player()),
                round_up: true,
            },
        }),
        Ability::equip(mana("{3}")),
    ])
    .card();
