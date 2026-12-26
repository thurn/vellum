// Generated from the card store by `just card header`: notes go below the end marker.
//! Undercellar Myconid {2}{G}
//! Creature — Fungus, 1/2
//!
//! Whenever this creature enters or dies, create a 1/1 green Saproling creature token.
//! {T}: Add one mana of any color.
// End of the generated card header.
// Provisional (unread 6f0590f978a3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Undercellar Myconid
static SAPROLING: CardDef = Token::SaprolingToken.card();
static JOINED_EFFECT_1: Effect = create_tokens(you(), &SAPROLING, 1);

pub static CARD: CardDef = Printed::UndercellarMyconid
    .abilities(&[
        when_enters(&JOINED_EFFECT_1),
        Ability::triggered(&Trigger::DIES)
            .effect(&JOINED_EFFECT_1)
            .in_paragraph_before(),
        Ability::tap_for_mana(ManaSet::any_color(1)),
    ])
    .card()
    .creating(&[&SAPROLING]);
