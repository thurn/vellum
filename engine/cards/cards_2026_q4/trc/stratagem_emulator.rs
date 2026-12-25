// Generated from the card store by `just card header`: notes go below the end marker.
//! Stratagem Emulator {2}{W}
//! Artifact Creature — Borg, 2/1
//!
//! When this creature dies, create X 1/1 colorless Borg artifact creature tokens, where X is its
//! power.
// End of the generated card header.
// Provisional (unread 345d3adb7b4b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Stratagem Emulator
static BORG: CardDef = Token::BorgToken.card();

pub static CARD: CardDef = Printed::StratagemEmulator
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .where_x()
        .effect(&create_tokens_arriving(
            you(),
            &BORG,
            Amount::Power(Objects::This),
            Arrival::NONE,
        ))])
    .card()
    .creating(&[&BORG]);
