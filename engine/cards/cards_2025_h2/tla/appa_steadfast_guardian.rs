// Generated from the card store by `just card header`: notes go below the end marker.
//! Appa, Steadfast Guardian {2}{W}{W}
//! Legendary Creature — Bison Ally, 3/4
//!
//! Flash
//! Flying
//! When Appa enters, airbend any number of other target nonland permanents you control. (Exile
//! them. While each one is exiled, its owner may cast it for {2} rather than its mana cost.)
//! Whenever you cast a spell from exile, create a 1/1 white Ally creature token.
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

static ALLY: CardDef = Token::AllyToken.card();

pub static CARD: CardDef = Printed::AppaSteadfastGuardian
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[
        when_enters(&airbend(target())).target(
            &TargetSpec::permanent(Filter::All(&[nonland(), yours()]))
                .range(0, u8::MAX)
                .other(),
        ),
        Ability::triggered(&Trigger::casts_from(Players::You, Filter::Any, Zone::Exile))
            .effect(&create_tokens(you(), &ALLY, 1)),
    ])
    .card()
    .creating(&[&ALLY]);
