// Generated from the card store by `just card header`: notes go below the end marker.
//! Bone-Cairn Butcher {1}{R}{W}{B}
//! Creature — Demon, 4/4
//!
//! Mobilize 2 (Whenever this creature attacks, create two tapped and attacking 1/1 red Warrior
//! creature tokens. Sacrifice them at the beginning of the next end step.)
//! Attacking tokens you control have deathtouch.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static WARRIOR: CardDef = Token::WarriorToken.card();

pub static CARD: CardDef = Printed::BoneCairnButcher
    .abilities(&[
        Ability::mobilize(&sequence(&Ability::mobilize_steps(
            Amount::Fixed(2),
            1,
            &WARRIOR,
        ))),
        Ability::mobilize_sacrifice(),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[Filter::Attacking, Filter::Token, yours()])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
        }),
    ])
    .card()
    .creating(&[&WARRIOR]);
