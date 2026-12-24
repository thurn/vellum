// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Warhorse {3}{B}
//! Creature — Phyrexian Horse, 3/3
//!
//! Kicker {W} (You may pay an additional {W} as you cast this spell.)
//! When this creature enters, if it was kicked, create a 1/1 white Soldier creature token.
//! {1}, Sacrifice another creature: This creature gets +2/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 4d9209a5a31d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Phyrexian Warhorse
static SOLDIER: CardDef = Token::SoldierTokenW.card();

pub static CARD: CardDef = Printed::PhyrexianWarhorse
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Paid(CastingKind::Kicker))
            .effect(&create_tokens(you(), &SOLDIER, 1)),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::sacrifice_another(Filter::Types(Types::CREATURE))],
        ))
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .casting(&[CastingOption::Kicker {
        cost: mana("{W}"),
        min_x: 0,
        parts: &[],
    }])
    .card()
    .creating(&[&SOLDIER]);
