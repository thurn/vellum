// Generated from the card store by `just card header`: notes go below the end marker.
//! Eardrum Rattler {1}{R}
//! Creature — Human Bard, 2/2
//!
//! {1}, {T}: Another target creature you control with power 2 or less can't be blocked this turn.
// End of the generated card header.
// Provisional (unread aaccb5f7e7f8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EardrumRattler
    .abilities(
        &[Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        power_at_most(2),
                    ]),
                )
                .other(),
            )
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(target()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ))],
    )
    .card();
