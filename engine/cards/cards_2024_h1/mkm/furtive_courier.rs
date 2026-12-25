// Generated from the card store by `just card header`: notes go below the end marker.
//! Furtive Courier {2}{U}
//! Creature — Merfolk Advisor, 3/2
//!
//! This creature can't be blocked as long as you've sacrificed an artifact this turn.
//! Whenever this creature attacks, draw a card, then discard a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const AN_ARTIFACT: Filter = Filter::Types(Types::ARTIFACT);

const SACRIFICED_ARTIFACT: Condition = Condition::SacrificedThisTurn(Players::You, &AN_ARTIFACT);

static UNBLOCKABLE: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::BeBlocked(this()),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::FurtiveCourier
    .abilities(&[
        Ability::rule_change(&UNBLOCKABLE).only_if(&SACRIFICED_ARTIFACT),
        whenever_attacks(&sequence(&[draw(you(), 1), discard(you(), 1)])),
    ])
    .card();
