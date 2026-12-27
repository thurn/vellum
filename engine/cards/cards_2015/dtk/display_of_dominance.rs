// Generated from the card store by `just card header`: notes go below the end marker.
//! Display of Dominance {1}{G}
//! Instant
//!
//! Choose one —
//! • Destroy target blue or black noncreature permanent.
//! • Permanents you control can't be the targets of blue or black spells your opponents control
//! this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BLUE_OR_BLACK: Filter = Filter::Colors(Colors::BLUE.union(Colors::BLACK));

pub static CARD: CardDef = Printed::DisplayOfDominance
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &destroy(target()),
            &[TargetSpec::permanent(Filter::All(&[
                BLUE_OR_BLACK,
                Filter::Not(&Filter::Types(Types::CREATURE)),
            ]))],
        ),
        Mode::new(
            &change_rule(
                &RuleChange {
                    players: you(),
                    what: Governed::CantBeTargetedByOpponentsSpells {
                        objects: permanents(Filter::Whose(&you())),
                        spells: BLUE_OR_BLACK,
                    },
                    when: When::Never,
                },
                Duration::EndOfTurn,
            ),
            &[],
        ),
    ]))])
    .card();
