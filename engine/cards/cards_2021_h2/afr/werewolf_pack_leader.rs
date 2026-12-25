// Generated from the card store by `just card header`: notes go below the end marker.
//! Werewolf Pack Leader {G}{G}
//! Creature — Human Werewolf, 3/3
//!
//! Pack tactics — Whenever this creature attacks, if you attacked with creatures with total power 6
//! or greater this combat, draw a card.
//! {3}{G}: Until end of turn, this creature has base power and toughness 5/3, gains trample, and is
//! a Werewolf.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WerewolfPackLeader
    .abilities(&[
        pack_tactics(&draw(you(), 1)),
        Ability::activated(Cost::mana(mana("{3}{G}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(5), &Amount::Fixed(3)),
                Modification::AddKeywords(Keywords::TRAMPLE),
                // It stops being a Human.
                Modification::SetSubtype(Subtype::Werewolf),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card();
