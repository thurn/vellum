// Generated from the card store by `just card header`: notes go below the end marker.
//! Josu Vess, Lich Knight {2}{B}{B}
//! Legendary Creature — Zombie Knight, 4/5
//!
//! Kicker {5}{B} (You may pay an additional {5}{B} as you cast this spell.)
//! Menace
//! When Josu Vess enters, if he was kicked, create eight 2/2 black Zombie Knight creature tokens
//! with menace.
// End of the generated card header.
// Provisional (unread c4249abbf22d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Josu Vess, Lich Knight
static ZOMBIE_KNIGHT: CardDef = Token::ZombieKnightToken.keywords(Keywords::MENACE).card();

pub static CARD: CardDef = Printed::JosuVessLichKnight
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Paid(CastingKind::Kicker))
        .effect(&create_tokens(you(), &ZOMBIE_KNIGHT, 8))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{5}{B}"),
        min_x: 0,
        parts: &[],
    }])
    .card()
    .creating(&[&ZOMBIE_KNIGHT]);
