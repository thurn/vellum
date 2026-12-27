// Generated from the card store by `just card header`: notes go below the end marker.
//! Aurelia's Fury {X}{R}{W}
//! Instant
//!
//! Aurelia's Fury deals X damage divided as you choose among any number of targets. Tap each
//! creature dealt damage this way. Players dealt damage this way can't cast noncreature spells this
//! turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AureliasFury
    .abilities(&[Ability::spell()
        .target(&TargetSpec {
            up_to_x: true,
            optional: true,
            ..TargetSpec::any_target()
        })
        .effect(&sequence(&[
            deal_x_divided(),
            Effect::Tap(matching(&those(), creature())),
            change_rule(
                &RuleChange {
                    players: Players::DamagedThisWay,
                    what: Governed::CastSpells(Filter::Not(&creature())),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
