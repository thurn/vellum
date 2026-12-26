// Generated from the card store by `just card header`: notes go below the end marker.
//! Teferi, Timeless Voyager {4}{U}{U}
//! Legendary Planeswalker — Teferi, loyalty 4
//!
//! +1: Draw a card.
//! −3: Put target creature on top of its owner's library.
//! −8: Each creature target opponent controls phases out. Until the end of your next turn, they
//! can't phase in. (Treat them and anything attached to them as though they don't exist.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::TeferiTimelessVoyager
    .abilities(&[
        Ability::loyalty(1).effect(&draw(you(), 1)),
        Ability::loyalty(-3)
            .target(&TargetSpec::creature())
            .effect(&put_into_library(target(), LibraryPosition::Top)),
        Ability::loyalty(-8)
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                phase_out(permanents_controlled_by(
                    &const { target_player() },
                    creature(),
                )),
                Effect::ChangeRule {
                    rule: &RuleChange {
                        players: Players::You,
                        what: Governed::CantPhaseIn(those()),
                        when: When::Never,
                    },
                    duration: Duration::EndOfYourNextTurn,
                },
            ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();
