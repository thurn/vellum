// Generated from the card store by `just card header`: notes go below the end marker.
//! Tangled Colony {1}{B}
//! Creature — Rat, 3/2
//!
//! This creature can't block.
//! When this creature dies, create X 1/1 black Rat creature tokens with "This token can't block,"
//! where X is the amount of damage dealt to it this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CANT_BLOCK: Ability = Ability::rule_change(&RuleChange {
    players: Players::You,
    what: Governed::Block(Objects::This),
    when: When::Never,
});

// Token printings as made by: Tangled Colony
static RAT: CardDef = Token::RatToken.abilities(&[CANT_BLOCK]).card();

pub static CARD: CardDef = Printed::TangledColony
    .abilities(&[
        CANT_BLOCK,
        Ability::triggered(&Trigger::DIES)
            .where_x()
            .effect(&create_tokens_arriving(
                you(),
                &RAT,
                Amount::DamageTakenThisTurn(&Objects::This),
                Arrival::NONE,
            )),
    ])
    .card()
    .creating(&[&RAT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
