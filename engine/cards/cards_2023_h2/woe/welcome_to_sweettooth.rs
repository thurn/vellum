// Generated from the card store by `just card header`: notes go below the end marker.
//! Welcome to Sweettooth {1}{G}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Create a 1/1 white Human creature token.
//! II — Create a Food token.
//! III — Put X +1/+1 counters on target creature you control, where X is one plus the number of
//! Foods you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

// Token printings as made by: Welcome to Sweettooth
static HUMAN: CardDef = Token::HumanToken.card();

pub static CARD: CardDef = Printed::WelcomeToSweettooth
    .abilities(&[
        Ability::chapter(1).effect(&create_tokens(you(), &HUMAN, 1)),
        Ability::chapter(2).effect(&create_tokens(you(), &FOOD, 1)),
        Ability::chapter(3)
            .target(&TargetSpec::permanent(Filter::All(&[creature(), yours()])))
            .effect(&Effect::AddCounters {
                objects: target(),
                kind: CounterKind::PlusOne,
                count: Amount::Sum(
                    &Amount::Fixed(1),
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Food),
                        yours(),
                    ]))),
                ),
            }),
    ])
    .card()
    .creating(&[&HUMAN, &FOOD]);
