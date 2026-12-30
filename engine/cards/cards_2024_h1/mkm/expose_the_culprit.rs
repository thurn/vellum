// Generated from the card store by `just card header`: notes go below the end marker.
//! Expose the Culprit {1}{R}
//! Instant
//!
//! Choose one or both —
//! • Turn target face-down creature face up.
//! • Exile any number of face-up creatures you control with disguise in a face-down pile, shuffle
//! that pile, then cloak them. (To cloak a card, put it onto the battlefield face down as a 2/2
//! creature with ward {2}. Turn it face up any time for its mana cost if it's a creature card.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Any number of face-up creatures you control with disguise".
static DISGUISED: Objects = permanents(Filter::All(&[
    creature(),
    yours(),
    Filter::Not(&Filter::FaceDown),
    Filter::HasDisguise,
]));

pub static CARD: CardDef = Printed::ExposeTheCulprit
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::range(1, 2),
        &[
            Mode::new(
                &turn_face_up(target()),
                &[TargetSpec::permanent(Filter::All(&[
                    creature(),
                    Filter::FaceDown,
                ]))],
            ),
            Mode::new(
                &sequence(&[
                    choose_any_number(you(), DISGUISED, Prompt::new(Purpose::Choose)),
                    Effect::Keyword(&KeywordEffect::FaceDown(FaceDownEffect::CloakShuffled(
                        Objects::Those,
                    ))),
                ]),
                &[],
            ),
        ],
    ))])
    .card();
