// Generated from the card store by `just card header`: notes go below the end marker.
//! Vernal Sovereign {4}{G}{W}
//! Creature — Elemental Elk, 4/4
//!
//! Whenever this creature enters or attacks, create a green and white Elemental creature token with
//! "This token's power and toughness are each equal to the number of creatures you control."
// End of the generated card header.
// Provisional (unread 9831e515df91, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Vernal Sovereign
static ELEMENTAL: CardDef = Token::ElementalTokenWg
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
        )],
    })])
    .card();
static PAIRED_EFFECT_1: Effect = create_tokens(you(), &ELEMENTAL, 1);

pub static CARD: CardDef = Printed::VernalSovereign
    .abilities(&[
        when_enters(&PAIRED_EFFECT_1),
        whenever_attacks(&PAIRED_EFFECT_1).in_paragraph_before(),
    ])
    .card()
    .creating(&[&ELEMENTAL]);
