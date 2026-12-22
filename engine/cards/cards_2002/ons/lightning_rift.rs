// Generated from the card store by `just card header`: notes go below the end marker.
//! Lightning Rift {1}{R}
//! Enchantment
//!
//! Whenever a player cycles a card, you may pay {1}. If you do, this enchantment deals 2 damage to
//! any target.
// End of the generated card header.
// Phase draft 5059a1dd1cc6: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LightningRift
    .abilities(&[Ability::triggered(
        &const { Trigger::cycles(Players::EachPlayer, vellum_card::Subject::A(Filter::Any)) },
    )
    .target(&TargetSpec::any_target())
    .effect(&sequence(&[
        may_pay(you(), mana("{1}")),
        if_then(if_you_do(), &deal_damage_to_any_target(2)),
    ]))])
    .card();
