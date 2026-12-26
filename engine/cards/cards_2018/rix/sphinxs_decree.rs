// Generated from the card store by `just card header`: notes go below the end marker.
//! Sphinx's Decree {1}{W}
//! Sorcery
//!
//! Each opponent can't cast instant or sorcery spells during that player's next turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each opponent can't cast instant or sorcery spells during that player's next turn."
const NO_INSTANTS_OR_SORCERIES: RuleChange = RuleChange {
    players: Players::EachOpponent,
    what: Governed::CastSpells(instant_or_sorcery()),
    when: When::Never,
};

pub static CARD: CardDef = Printed::SphinxsDecree
    .abilities(&[Ability::spell().effect(&change_rule(
        &NO_INSTANTS_OR_SORCERIES,
        Duration::DuringTheirNextTurn,
    ))])
    .card();
