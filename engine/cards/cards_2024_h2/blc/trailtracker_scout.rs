// Generated from the card store by `just card header`: notes go below the end marker.
//! Trailtracker Scout {1}{G}
//! Creature — Raccoon Scout, 1/3
//!
//! {T}: Add one mana of any color.
//! Whenever you expend 8, return up to one target permanent card from your graveyard to your hand.
//! (You expend 8 as you spend your eighth total mana to cast spells during a turn.)
// End of the generated card header.
// Provisional (unread 008407ec8c48, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TrailtrackerScout
    .abilities(&[
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::triggered(&Trigger::expends(Players::You, 8))
            .target(&TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&return_to_hand(target())),
    ])
    .card();
