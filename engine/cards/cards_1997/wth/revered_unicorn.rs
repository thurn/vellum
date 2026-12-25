// Generated from the card store by `just card header`: notes go below the end marker.
//! Revered Unicorn {1}{W}
//! Creature — Unicorn, 2/3
//!
//! Cumulative upkeep {1} (At the beginning of your upkeep, put an age counter on this permanent,
//! then sacrifice it unless you pay its upkeep cost for each age counter on it.)
//! When this creature leaves the battlefield, you gain life equal to the number of age counters on
//! it.
// End of the generated card header.
// Provisional (unread b66e9f49b6b7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReveredUnicorn
    .abilities(&[
        Ability::cumulative_upkeep(Cost::mana(mana("{1}"))),
        Ability::triggered(&Trigger::LEAVES).effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Counters(Objects::This, CounterKind::Age),
        }),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
