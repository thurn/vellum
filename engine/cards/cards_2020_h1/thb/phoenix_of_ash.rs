// Generated from the card store by `just card header`: notes go below the end marker.
//! Phoenix of Ash {1}{R}{R}
//! Creature — Phoenix, 2/2
//!
//! Flying, haste
//! {2}{R}: This creature gets +2/+0 until end of turn.
//! Escape—{2}{R}{R}, Exile three other cards from your graveyard. (You may cast this card from your
//! graveyard for its escape cost.)
//! This creature escapes with a +1/+1 counter on it.
// End of the generated card header.
// Provisional (unread c80287ae1cff, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhoenixOfAsh
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[
        Ability::activated(Cost::mana(mana("{2}{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        )),
        Ability::escape(),
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(1),
        ))
        .only_if(&Condition::Paid(CastingKind::Escape)),
    ])
    .casting(&[CastingOption::Escape {
        cost: mana("{2}{R}{R}"),
        parts: &[CostPart::exile_other(3, Zone::Graveyard, Filter::Any)],
    }])
    .card();
