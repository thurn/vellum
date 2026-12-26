// Generated from the card store by `just card header`: notes go below the end marker.
//! Jamuraan Lion {2}{W}
//! Creature — Cat, 3/1
//!
//! {W}, {T}: Target creature can't block this turn.
// End of the generated card header.
// Provisional (unread 3a9637eea874, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JamuraanLion
    .abilities(
        &[Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Block(target()),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            ))],
    )
    .card();
