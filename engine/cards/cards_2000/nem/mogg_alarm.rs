// Generated from the card store by `just card header`: notes go below the end marker.
//! Mogg Alarm {1}{R}{R}
//! Sorcery
//!
//! You may sacrifice two Mountains rather than pay this spell's mana cost.
//! Create two 1/1 red Goblin creature tokens.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Mogg Alarm
static GOBLIN: CardDef = Token::GoblinToken.card();

pub static CARD: CardDef = Printed::MoggAlarm
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &GOBLIN, 2))])
    .casting(&[CastingOption::alternative(
        ManaCost::NONE,
        &[CostPart::sacrifice_n(Filter::Subtype(Subtype::Mountain), 2)],
    )])
    .card()
    .creating(&[&GOBLIN]);
