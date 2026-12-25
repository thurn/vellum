// Generated from the card store by `just card header`: notes go below the end marker.
//! Alchemist's Vial {2}
//! Artifact
//!
//! When this artifact enters, draw a card.
//! {1}, {T}, Sacrifice this artifact: Target creature can't attack or block this turn.
// End of the generated card header.
// Provisional (unread b7ffc0962f25, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AlchemistsVial
    .abilities(&[
        when_enters(&draw(you(), 1)),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP, CostPart::SACRIFICE]))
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
    .card();
