// Generated from the card store by `just card header`: notes go below the end marker.
//! Of Herbs and Stewed Rabbit {2}{W}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Put a +1/+1 counter on up to one target creature. Create a Food token.
//! II — Draw a card. Create a Food token.
//! III — Create a 1/1 white Halfling creature token for each Food you control.
// End of the generated card header.
// Provisional (unread 21edc2ca97b2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Of Herbs and Stewed Rabbit
use crate::tokens::FOOD;
static HALFLING: CardDef = Token::HalflingToken.card();

pub static CARD: CardDef = Printed::OfHerbsAndStewedRabbit
    .abilities(&[
        Ability::chapter(1)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&sequence(&[
                add_counters(target(), CounterKind::PlusOne, 1),
                create_tokens(you(), &FOOD, 1),
            ])),
        Ability::chapter(2).effect(&sequence(&[draw(you(), 1), create_tokens(you(), &FOOD, 1)])),
        Ability::chapter(3).effect(&create_tokens_arriving(
            you(),
            &HALFLING,
            Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Food),
                Filter::Whose(&Players::You),
            ]))),
            Arrival::NONE,
        )),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card()
    .creating(&[&FOOD, &HALFLING]);
