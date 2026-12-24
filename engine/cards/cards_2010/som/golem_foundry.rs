// Generated from the card store by `just card header`: notes go below the end marker.
//! Golem Foundry {3}
//! Artifact
//!
//! Whenever you cast an artifact spell, you may put a charge counter on this artifact.
//! Remove three charge counters from this artifact: Create a 3/3 colorless Golem artifact creature
//! token.
// End of the generated card header.
// Provisional (unread 2511eaf64de0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Golem Foundry
static GOLEM: CardDef = Token::GolemToken.card();

pub static CARD: CardDef = Printed::GolemFoundry
    .abilities(&[
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Types(Types::ARTIFACT),
        ))
        .effect(&may(you(), &add_counters(this(), CounterKind::Charge, 1))),
        Ability::activated(Cost::of_parts(&[CostPart::remove_n(
            CounterKind::Charge,
            3,
        )]))
        .effect(&create_tokens(you(), &GOLEM, 1)),
    ])
    .card()
    .creating(&[&GOLEM]);
