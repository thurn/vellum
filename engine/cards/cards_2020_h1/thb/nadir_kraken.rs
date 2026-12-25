// Generated from the card store by `just card header`: notes go below the end marker.
//! Nadir Kraken {1}{U}{U}
//! Creature — Kraken, 2/3
//!
//! Whenever you draw a card, you may pay {1}. If you do, put a +1/+1 counter on this creature and
//! create a 1/1 blue Tentacle creature token.
// End of the generated card header.
// Provisional (unread dce8f21d6b4f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Nadir Kraken
static TENTACLE: CardDef = Token::TentacleToken.card();

pub static CARD: CardDef = Printed::NadirKraken
    .abilities(&[
        Ability::triggered(&const { Trigger::draws(Players::You) }).effect(&sequence(&[
            may_pay(you(), mana("{1}")),
            if_then(
                if_you_do(),
                &sequence(&[
                    add_counters(this(), CounterKind::PlusOne, 1),
                    create_tokens(you(), &TENTACLE, 1),
                ]),
            ),
        ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Stop, Join::And])])
    .card()
    .creating(&[&TENTACLE]);
