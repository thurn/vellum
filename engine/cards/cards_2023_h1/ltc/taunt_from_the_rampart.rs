// Generated from the card store by `just card header`: notes go below the end marker.
//! Taunt from the Rampart {3}{R}{W}
//! Sorcery
//!
//! Goad all creatures your opponents control. Until your next turn, those creatures can't block.
//! (Until your next turn, those creatures attack each combat if able and attack a player other than
//! you if able.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const THEIRS: Objects = permanents(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::EachOpponent),
]));

static NO_BLOCKS: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::Block(Objects::Those),
    when: When::Never,
};

pub static CARD: CardDef = Printed::TauntFromTheRampart
    .abilities(&[Ability::spell().effect(&sequence(&[
        goad(THEIRS),
        change_rule(&NO_BLOCKS, Duration::UntilYourNextTurn),
    ]))])
    .card();
