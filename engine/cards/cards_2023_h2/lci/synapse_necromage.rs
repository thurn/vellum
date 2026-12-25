// Generated from the card store by `just card header`: notes go below the end marker.
//! Synapse Necromage {2}{B}
//! Creature — Fungus Wizard, 3/1
//!
//! When this creature dies, create two 1/1 black Fungus creature tokens with "This token can't
//! block."
// End of the generated card header.
// Provisional (unread 0d3569bf6355, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Synapse Necromage
static FUNGUS: CardDef = Token::FungusToken
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(Objects::This),
        when: When::Never,
    })])
    .card();

pub static CARD: CardDef = Printed::SynapseNecromage
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &FUNGUS, 2))])
    .card()
    .creating(&[&FUNGUS]);
