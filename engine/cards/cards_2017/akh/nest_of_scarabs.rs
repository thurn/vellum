// Generated from the card store by `just card header`: notes go below the end marker.
//! Nest of Scarabs {2}{B}
//! Enchantment
//!
//! Whenever you put one or more -1/-1 counters on a creature, create that many 1/1 black Insect
//! creature tokens.
// End of the generated card header.
// Provisional (unread 3590f2ec7387, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Nest of Scarabs
static INSECT: CardDef = Token::InsectTokenB.card();

pub static CARD: CardDef = Printed::NestOfScarabs
    .abilities(&[Ability::triggered(
        &const {
            Trigger::counters_put(
                Some(CounterKind::MinusOne),
                vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
            )
            .batched()
            .whose(Players::You)
        },
    )
    .effect(&create_tokens_arriving(
        you(),
        &INSECT,
        Amount::Carried,
        Arrival::NONE,
    ))])
    .card()
    .creating(&[&INSECT]);
