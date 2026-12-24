// Generated from the card store by `just card header`: notes go below the end marker.
//! Aurora Eidolon {3}{W}
//! Creature — Spirit, 2/2
//!
//! {W}, Sacrifice this creature: Prevent the next 3 damage that would be dealt to any target this
//! turn.
//! Whenever you cast a multicolored spell, you may return this card from your graveyard to your
//! hand.
// End of the generated card header.
// Provisional (unread 2c12dff275b0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::AuroraEidolon
    .abilities(&[
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::any_target())
            .effect(&prevent_next_damage(Recipients::target(SpecIx::new(0)), 3)),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Multicolored))
            .in_graveyard()
            .effect(&may(you(), &return_to_hand(this()))),
    ])
    .card();
