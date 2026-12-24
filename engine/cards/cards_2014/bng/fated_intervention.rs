// Generated from the card store by `just card header`: notes go below the end marker.
//! Fated Intervention {2}{G}{G}{G}
//! Instant
//!
//! Create two 3/3 green Centaur enchantment creature tokens. If it's your turn, scry 2.
// End of the generated card header.
// Provisional (unread 4f110d93aebc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Fated Intervention
static CENTAUR: CardDef = Token::CentaurToken.card();

pub static CARD: CardDef = Printed::FatedIntervention
    .abilities(&[Ability::spell().effect(&sequence(&[
        create_tokens(you(), &CENTAUR, 2),
        if_then(Condition::TurnOf(Players::You), &scry(you(), 2)),
    ]))])
    .card()
    .creating(&[&CENTAUR]);
