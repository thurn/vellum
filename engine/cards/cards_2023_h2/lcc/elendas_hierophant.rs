// Generated from the card store by `just card header`: notes go below the end marker.
//! Elenda's Hierophant {2}{W}
//! Creature — Vampire Cleric, 1/1
//!
//! Flying
//! Whenever you gain life, put a +1/+1 counter on this creature.
//! When this creature dies, create X 1/1 white Vampire creature tokens with lifelink, where X is
//! its power.
// End of the generated card header.
// Provisional (unread 41b3546d80db, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Elenda's Hierophant
static VAMPIRE: CardDef = Token::VampireToken.keywords(Keywords::LIFELINK).card();

pub static CARD: CardDef = Printed::ElendasHierophant
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
        Ability::triggered(&Trigger::DIES)
            .where_x()
            .effect(&create_tokens_arriving(
                you(),
                &VAMPIRE,
                Amount::Power(Objects::This),
                Arrival::NONE,
            )),
    ])
    .card()
    .creating(&[&VAMPIRE]);
