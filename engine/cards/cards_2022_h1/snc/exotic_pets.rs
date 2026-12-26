// Generated from the card store by `just card header`: notes go below the end marker.
//! Exotic Pets {1}{W}{U}
//! Instant
//!
//! Create two 1/1 blue Fish creature tokens with "This token can't be blocked." Then for each kind
//! of counter among creatures you control, put a counter of that kind on either of those tokens.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static FISH: CardDef = Token::FishToken
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BeBlocked(Objects::This),
        when: When::AsUsual,
    })])
    .card();

pub static CARD: CardDef = Printed::ExoticPets
    .abilities(&[Ability::spell().effect(&sequence(&[
        create_tokens(you(), &FISH, 2),
        put_each_kind_among(permanents(creature_you_control()), those()),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::StopThen])])
    .card()
    .creating(&[&FISH]);
