// Generated from the card store by `just card header`: notes go below the end marker.
//! Vibranium Mining Mech {4}
//! Artifact — Vehicle, 6/6
//!
//! Trample
//! Whenever this Vehicle enters or attacks, create a tapped Vibranium token. (It's an artifact with
//! indestructible and "{T}: Add {C}. This mana can't be spent to cast a nonartifact spell.")
//! {2}: This Vehicle gets +1/+0 until end of turn.
//! Crew 2
// End of the generated card header.
// Provisional (unread e3fae8e9f24b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::VIBRANIUM;
static PAIRED_EFFECT_0: Effect = create_tapped_tokens(you(), &VIBRANIUM, 1);

pub static CARD: CardDef = Printed::VibraniumMiningMech
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        when_enters(&PAIRED_EFFECT_0),
        whenever_attacks(&PAIRED_EFFECT_0).in_paragraph_before(),
        Ability::activated(Cost::mana(mana("{2}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        )),
        Ability::crew(2),
    ])
    .card()
    .creating(&[&VIBRANIUM]);
