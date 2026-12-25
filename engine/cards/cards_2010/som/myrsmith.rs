// Generated from the card store by `just card header`: notes go below the end marker.
//! Myrsmith {1}{W}
//! Creature — Human Artificer, 2/1
//!
//! Whenever you cast an artifact spell, you may pay {1}. If you do, create a 1/1 colorless Myr
//! artifact creature token.
// End of the generated card header.
// Provisional (unread 909db43fd4df, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Myrsmith
static MYR: CardDef = Token::MyrToken.card();

pub static CARD: CardDef = Printed::Myrsmith
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Types(Types::ARTIFACT),
    ))
    .effect(&sequence(&[
        may_pay(you(), mana("{1}")),
        if_then(if_you_do(), &create_tokens(you(), &MYR, 1)),
    ]))])
    .card()
    .creating(&[&MYR]);
