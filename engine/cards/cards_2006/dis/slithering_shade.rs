// Generated from the card store by `just card header`: notes go below the end marker.
//! Slithering Shade {B}
//! Creature — Shade, 0/1
//!
//! Defender (This creature can't attack.)
//! {B}: This creature gets +1/+1 until end of turn.
//! Hellbent — This creature can attack as though it didn't have defender as long as you have no
//! cards in hand.
// End of the generated card header.
// Provisional (unread df0eee72fcf7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SlitheringShade
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{B}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
        Ability::rule_change(&attack_despite_defender(Objects::This)).only_if(&Condition::Compare(
            Amount::Count(&hand_of(&Players::You)),
            Comparison::Equal,
            Amount::Fixed(0),
        )),
    ])
    .flavor_words(&[FlavorWord::new(1, "Hellbent")])
    .card();
