// Generated from the card store by `just card header`: notes go below the end marker.
//! Sergeant-at-Arms {2}{W}
//! Creature — Human Soldier, 2/3
//!
//! Kicker {2}{W} (You may pay an additional {2}{W} as you cast this spell.)
//! When this creature enters, if it was kicked, create two 1/1 white Soldier creature tokens.
// End of the generated card header.
// Provisional (unread be4cfc39024b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Sergeant-at-Arms
static SOLDIER: CardDef = Token::SoldierToken.card();

pub static CARD: CardDef = Printed::SergeantAtArms
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Paid(CastingKind::Kicker))
        .effect(&create_tokens(you(), &SOLDIER, 2))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{2}{W}"),
        min_x: 0,
        parts: &[],
    }])
    .card()
    .creating(&[&SOLDIER]);
