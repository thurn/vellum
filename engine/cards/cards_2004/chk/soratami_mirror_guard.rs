// Generated from the card store by `just card header`: notes go below the end marker.
//! Soratami Mirror-Guard {3}{U}
//! Creature — Moonfolk Wizard, 3/1
//!
//! Flying
//! {2}, Return a land you control to its owner's hand: Target creature with power 2 or less can't
//! be blocked this turn.
// End of the generated card header.
// Provisional (unread 636ec1b3d52c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoratamiMirrorGuard
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}"),
        &[CostPart::return_to_hand(Filter::All(&[
            Filter::Types(Types::LAND),
            Filter::Whose(&Players::You),
        ]))],
    ))
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::All(&[Filter::Types(Types::CREATURE), power_at_most(2)]),
    ))
    .effect(&change_rule(
        &RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(target()),
            when: When::AsUsual,
        },
        Duration::EndOfTurn,
    ))])
    .card();
