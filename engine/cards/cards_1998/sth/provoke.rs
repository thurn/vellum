// Generated from the card store by `just card header`: notes go below the end marker.
//! Provoke {1}{G}
//! Instant
//!
//! Untap target creature you don't control. That creature blocks this turn if able.
//! Draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "That creature blocks this turn if able."
static BLOCKS_THIS_TURN: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::BlocksAnyIfAble(target()),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::Provoke
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Whose(&Players::You)),
        ])))
        .effect(&sequence(&[
            Effect::Untap(target()),
            change_rule(&BLOCKS_THIS_TURN, Duration::EndOfTurn),
            draw(you(), 1),
        ]))])
    .card();
