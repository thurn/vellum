// Generated from the card store by `just card header`: notes go below the end marker.
//! Temur Charm {G}{U}{R}
//! Instant
//!
//! Choose one —
//! • Target creature you control gets +1/+1 until end of turn. It fights target creature you don't
//! control.
//! • Counter target spell unless its controller pays {3}.
//! • Creatures with power 3 or less can't block this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TemurCharm
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &sequence(&[
                modify(
                    target(),
                    &[Modification::ModifyPt(1, 1)],
                    Duration::EndOfTurn,
                ),
                fight(target(), nth_target(1)),
            ]),
            &[
                TargetSpec::permanent(creature_you_control()),
                TargetSpec::permanent(Filter::All(&[creature(), Filter::Not(&yours())])),
            ],
        ),
        Mode::new(
            &unless_its_controller_pays(&counter(target()), mana("{3}")),
            &[TargetSpec::one(TargetKind::Spell, Filter::Any)],
        ),
        Mode::new(
            &change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Block(permanents(Filter::All(&[creature(), power_at_most(3)]))),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            ),
            &[],
        ),
    ]))])
    .card();
