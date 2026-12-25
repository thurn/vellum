// Generated from the card store by `just card header`: notes go below the end marker.
//! Sanguine Evangelist {2}{W}
//! Creature — Vampire Cleric, 2/1
//!
//! Battle cry (Whenever this creature attacks, each other attacking creature gets +1/+0 until end
//! of turn.)
//! When this creature enters or dies, create a 1/1 black Bat creature token with flying.
// End of the generated card header.
// Provisional (unread ba33fe34608b, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Sanguine Evangelist
static BAT: CardDef = Token::BatToken.keywords(Keywords::FLYING).card();
static JOINED_EFFECT_1: Effect = create_tokens(you(), &BAT, 1);

pub static CARD: CardDef = Printed::SanguineEvangelist
    .abilities(&[
        Ability::battle_cry(),
        when_enters(&JOINED_EFFECT_1),
        Ability::triggered(&Trigger::DIES)
            .effect(&JOINED_EFFECT_1)
            .in_paragraph_before(),
    ])
    .card()
    .creating(&[&BAT]);
