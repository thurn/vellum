// Generated from the card store by `just card header`: notes go below the end marker.
//! Jhessian Balmgiver {1}{W}{U}
//! Creature — Human Cleric, 1/1
//!
//! {T}: Prevent the next 1 damage that would be dealt to any target this turn.
//! {T}: Target creature can't be blocked this turn.
// End of the generated card header.
// Provisional (unread 19ebe8d3ee84, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::JhessianBalmgiver
    .abilities(&[
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::any_target())
            .effect(&prevent_next_damage(Recipients::target(SpecIx::new(0)), 1)),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::creature())
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(target()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            )),
    ])
    .card();
