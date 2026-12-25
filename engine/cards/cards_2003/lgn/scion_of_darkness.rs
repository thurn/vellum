// Generated from the card store by `just card header`: notes go below the end marker.
//! Scion of Darkness {5}{B}{B}{B}
//! Creature — Avatar, 6/6
//!
//! Trample
//! Whenever this creature deals combat damage to a player, you may put target creature card from
//! that player's graveyard onto the battlefield under your control.
//! Cycling {3} ({3}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (unread 3971c09db2d2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::ScionOfDarkness
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(
                &TargetSpec::one(TargetKind::GraveyardCard, Filter::Types(Types::CREATURE))
                    .that_player_controls(),
            )
            .effect(&may(
                you(),
                &put_onto_battlefield(&PutOnto {
                    objects: target(),
                    under: Some(you()),
                    tapped: false,
                    linked: false,
                    attacking: None,
                    counters: &[],
                    changed: &[],
                    attacking_if: None,
                    counters_if: None,
                }),
            )),
        Ability::cycling(mana("{3}")),
    ])
    .card();
