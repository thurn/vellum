// Generated from the card store by `just card header`: notes go below the end marker.
//! Firedrinker Satyr {R}
//! Creature — Satyr Shaman, 2/1
//!
//! Whenever this creature is dealt damage, it deals that much damage to you.
//! {1}{R}: This creature gets +1/+0 until end of turn and deals 1 damage to you.
// End of the generated card header.
// Provisional (unread 02184b94e788, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FiredrinkerSatyr
    .abilities(&[
        Ability::triggered(&Trigger::IS_DEALT_DAMAGE).effect(&Effect::DealDamage {
            to: Recipients::Players(you()),
            amount: Amount::Carried,
        }),
        Ability::activated(Cost::mana(mana("{1}{R}"))).effect(&sequence(&[
            modify(this(), &[Modification::ModifyPt(1, 0)], Duration::EndOfTurn),
            deal_damage_to(you(), 1),
        ])),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).joined(&[Join::And]),
    ])
    .card();
