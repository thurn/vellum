// Generated from the card store by `just card header`: notes go below the end marker.
//! Time of Ice {3}{U}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I, II — Tap target creature an opponent controls. It doesn't untap during its controller's untap
//! step for as long as you control this Saga.
//! III — Return all tapped creatures to their owners' hands.
// End of the generated card header.
// Provisional (unread cfd8b6cac339, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TimeOfIce
    .abilities(&[
        Ability::chapters::<1, 2>()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&sequence(&[
                Effect::Tap(target()),
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::UntapInUntapStep(target()),
                        when: When::Never,
                    },
                    Duration::WhileSource(SourceBound::YOU_CONTROL),
                ),
            ])),
        Ability::chapter(3).effect(&return_to_hand(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Tapped,
        ])))),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop])
        .refers(&[(0, Reference::It), (2, Reference::Name)])])
    .card();
