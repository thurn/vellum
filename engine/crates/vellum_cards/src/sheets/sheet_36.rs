//! Sticker sheet 36, "Unassuming Gelatinous Serpent".
//!
//! {TK}{TK} — When this permanent dies, return target noncreature, nonland card from your graveyard
//! to your hand.
//! {TK}{TK}{TK}{TK} — Whenever this creature deals combat damage to a player, that player mills
//! twice that many cards.

use super::prelude::*;

pub static SHEET: SheetEntry = SheetEntry::new(
    &[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Not(&Filter::Types(Types::CREATURE)),
                Filter::Not(&Filter::Types(Types::LAND)),
                Filter::Whose(&Players::You),
            ]),
        ))
        .effect(&return_to_hand(target()))],
    &[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&Effect::Mill {
            player: that_player(),
            count: Amount::Times(2, &Amount::Carried),
        }),
    ],
);
