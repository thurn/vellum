// Generated from the card store by `just card header`: notes go below the end marker.
//! Super-Skrull {1}{B}{B}{B}
//! Legendary Creature — Skrull Shapeshifter Villain, 4/5
//!
//! Flying
//! {2}{W}: Create a 0/4 colorless Wall creature token with defender.
//! {3}{G}: Super-Skrull gets +4/+4 until end of turn.
//! {4}{R}: Super-Skrull deals 4 damage to target creature.
//! {5}{U}: Target player draws four cards.
// End of the generated card header.
// Phase draft 927c45ced1dd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Super-Skrull
static WALL: CardDef = Token::WallTokenC04.keywords(Keywords::DEFENDER).card();

pub static CARD: CardDef = Printed::SuperSkrull
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{W}"))).effect(&create_tokens(you(), &WALL, 1)),
        Ability::activated(Cost::mana(mana("{3}{G}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(4, 4)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{4}{R}")))
            .target(&TargetSpec::creature())
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            }),
        Ability::activated(Cost::mana(mana("{5}{U}")))
            .target(&TargetSpec::player())
            .effect(&draw(target_player(), 4)),
    ])
    .card()
    .creating(&[&WALL]);
