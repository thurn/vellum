// Generated from the card store by `just card header`: notes go below the end marker.
//! Constable Odo {3}{W/U}{W/U}
//! Legendary Creature — Shapeshifter Detective, 4/3
//!
//! When Constable Odo enters, choose one —
//! • Tap target creature an opponent controls. Put two stun counters on it. (If a permanent with a
//! stun counter would become untapped, remove one from it instead.)
//! • Investigate twice. (To investigate, create a Clue token. It's an artifact with "{2}, Sacrifice
//! this token: Draw a card.")
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::CLUE;

static INVESTIGATE_TWICE: KeywordEffect = KeywordEffect::Investigate {
    player: Players::You,
    count: 2,
    token: &CLUE,
};

pub static CARD: CardDef = Printed::ConstableOdo
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(
                &sequence(&[
                    Effect::Tap(target()),
                    add_counters(target(), CounterKind::Stun, 2),
                ]),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::EachOpponent),
                    ]),
                )],
            ),
            Mode::new(&Effect::Keyword(&INVESTIGATE_TWICE), &[]),
        ])),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop])
        .refers(&[(1, Reference::It)])])
    .card()
    .creating(&[&CLUE]);
