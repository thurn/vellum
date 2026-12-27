// Generated from the card store by `just card header`: notes go below the end marker.
//! Chasm Skulker {2}{U}
//! Creature — Squid Horror, 1/1
//!
//! Whenever you draw a card, put a +1/+1 counter on this creature.
//! When this creature dies, create X 1/1 blue Squid creature tokens with islandwalk, where X is the
//! number of +1/+1 counters on this creature. (They can't be blocked as long as defending player
//! controls an Island.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Chasm Skulker
static SQUID: CardDef = Token::SquidToken.keywords(Keywords::ISLANDWALK).card();

pub static CARD: CardDef = Printed::ChasmSkulker
    .abilities(&[
        Ability::triggered(&const { Trigger::draws(Players::You) }).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
        Ability::triggered(&Trigger::DIES)
            .where_x()
            .effect(&create_tokens_arriving(
                you(),
                &SQUID,
                Amount::Counters(Objects::This, CounterKind::PlusOne),
                Arrival::NONE,
            )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::Name)])])
    .card()
    .creating(&[&SQUID]);
