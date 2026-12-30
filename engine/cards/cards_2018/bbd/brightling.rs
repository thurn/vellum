// Generated from the card store by `just card header`: notes go below the end marker.
//! Brightling {1}{W}{W}
//! Creature — Shapeshifter, 3/3
//!
//! {W}: This creature gains vigilance until end of turn.
//! {W}: This creature gains lifelink until end of turn.
//! {W}: Return this creature to its owner's hand.
//! {1}: This creature gets +1/-1 or -1/+1 until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Brightling
    .abilities(&[
        Ability::activated(Cost::mana(mana("{W}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::VIGILANCE)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{W}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::LIFELINK)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{W}"))).effect(&return_to_hand(this())),
        Ability::activated(Cost::mana(ManaCost::generic(1))).effect(&one_of(&[
            modify(
                this(),
                &[Modification::ModifyPt(1, -1)],
                Duration::EndOfTurn,
            ),
            modify(
                this(),
                &[Modification::ModifyPt(-1, 1)],
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::It)])])
    .card();
