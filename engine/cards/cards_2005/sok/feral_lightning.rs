// Generated from the card store by `just card header`: notes go below the end marker.
//! Feral Lightning {3}{R}{R}{R}
//! Sorcery
//!
//! Create three 3/1 red Elemental creature tokens with haste. Exile them at the beginning of the
//! next end step.
// End of the generated card header.
// Provisional (unread 5c2c5798fcac, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Feral Lightning
static ELEMENTAL: CardDef = Token::ElementalToken.keywords(Keywords::HASTE).card();

pub static CARD: CardDef = Printed::FeralLightning
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            create_tokens(you(), &ELEMENTAL, 3),
            delay_with(1, those()),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&exile(carried_object())),
    ])
    .card()
    .creating(&[&ELEMENTAL]);
