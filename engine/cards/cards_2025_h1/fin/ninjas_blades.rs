// Generated from the card store by `just card header`: notes go below the end marker.
//! Ninja's Blades {2}{B}
//! Artifact — Equipment
//!
//! Job select
//! Equipped creature gets +1/+1, is a Ninja in addition to its other types, and has "Whenever this
//! creature deals combat damage to a player, draw a card, then discard a card. That player loses
//! life equal to the discarded card's mana value."
//! Mutsunokami — Equip {2}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{HERO, job_select};

pub static CARD: CardDef = Printed::NinjasBlades
    .abilities(&[
        job_select(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddSubtype(Subtype::Ninja),
                Modification::grant(0),
            ],
        }),
        Ability::equip(mana("{2}")),
    ])
    .flavor_words(&[FlavorWord::new(2, "Mutsunokami")])
    .grants(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            draw(you(), 1),
            discard(you(), 1),
            Effect::LoseLife {
                player: that_player(),
                amount: Amount::ManaValue(those()),
            },
        ])),
    ])
    .card()
    .creating(&[&HERO]);
