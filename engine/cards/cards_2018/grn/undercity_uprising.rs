// Generated from the card store by `just card header`: notes go below the end marker.
//! Undercity Uprising {2}{B}{G}
//! Sorcery
//!
//! Creatures you control gain deathtouch until end of turn. Then target creature you control fights
//! target creature you don't control. (Each deals damage equal to its power to the other.)
// End of the generated card header.
// Provisional (unread b1a000fc4850, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UndercityUprising
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ),
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Whose(&Players::You)),
                ]),
            ),
        ])
        .effect(&sequence(&[
            modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
                Duration::EndOfTurn,
            ),
            fight(target(), nth_target(1)),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::StopThen])])
    .card();
