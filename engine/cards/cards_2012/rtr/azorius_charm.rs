// Generated from the card store by `just card header`: notes go below the end marker.
//! Azorius Charm {W}{U}
//! Instant
//!
//! Choose one —
//! • Creatures you control gain lifelink until end of turn.
//! • Draw a card.
//! • Put target attacking or blocking creature on top of its owner's library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AzoriusCharm
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                &[Modification::AddKeywords(Keywords::LIFELINK)],
                Duration::EndOfTurn,
            ),
            &[],
        ),
        Mode::new(&draw(you(), 1), &[]),
        Mode::new(
            &put_into_library(target(), LibraryPosition::Top),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
                ]),
            )],
        ),
    ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
