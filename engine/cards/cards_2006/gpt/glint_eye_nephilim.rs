// Generated from the card store by `just card header`: notes go below the end marker.
//! Glint-Eye Nephilim {U}{B}{R}{G}
//! Creature — Nephilim, 2/2
//!
//! Whenever this creature deals combat damage to a player, draw that many cards.
//! {1}, Discard a card: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Phase draft 173db4c16187: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlintEyeNephilim
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&Effect::Draw {
            player: you(),
            count: Amount::Carried,
        }),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::discard(Filter::Any)])).effect(
            &modify(this(), &[Modification::ModifyPt(1, 1)], Duration::EndOfTurn),
        ),
    ])
    .card();
