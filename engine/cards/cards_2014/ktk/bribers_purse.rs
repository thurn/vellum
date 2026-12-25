// Generated from the card store by `just card header`: notes go below the end marker.
//! Briber's Purse {X}
//! Artifact
//!
//! This artifact enters with X gem counters on it.
//! {1}, {T}, Remove a gem counter from this artifact: Target creature can't attack or block this
//! turn.
// End of the generated card header.
// Provisional (unread af95bb943227, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BribersPurse
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Gem,
            &Amount::X,
        )),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::TAP, CostPart::remove(CounterKind::Gem)],
        ))
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Attack(target()),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            ),
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Block(target()),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
