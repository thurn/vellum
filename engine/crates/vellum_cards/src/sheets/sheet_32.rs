//! Sticker sheet 32, "Geek Lotus Warrior".
//!
//! {TK}{TK} — {2}: This creature gets +2/+0 until end of turn.
//! {TK}{TK}{TK}{TK} — Whenever a creature enters under your control, this permanent deals 2
//! damage to target player.

use super::prelude::*;

const CREATURE_ENTERS: Trigger = Trigger::of(
    TriggerEvent::Enters,
    vellum_card::Subject::A(creature_you_control()),
);

pub static SHEET: SheetEntry = SheetEntry::new(
    &[Ability::activated(Cost::mana(mana("{2}"))).effect(&modify(
        this(),
        &[Modification::ModifyPt(2, 0)],
        Duration::EndOfTurn,
    ))],
    &[Ability::triggered(&CREATURE_ENTERS)
        .target(&TargetSpec::one(TargetKind::Player, Filter::Any))
        .effect(&Effect::DealDamage {
            to: Recipients::Players(target_player()),
            amount: Amount::Fixed(2),
        })],
);
