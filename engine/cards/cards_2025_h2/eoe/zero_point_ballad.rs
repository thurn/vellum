// Generated from the card store by `just card header`: notes go below the end marker.
//! Zero Point Ballad {X}{B}
//! Sorcery
//!
//! Destroy all creatures with toughness X or less. You lose X life. If X is 6 or more, return a
//! creature card put into a graveyard this way to the battlefield under your control.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZeroPointBallad
    .abilities(&[Ability::spell().effect(&sequence(&[
        destroy(permanents(Filter::All(&[
            creature(),
            Filter::stat(Stat::Toughness, Comparison::AtMost, StatValue::X),
        ]))),
        Effect::LoseLife {
            player: you(),
            amount: Amount::X,
        },
        if_then(
            Condition::Compare(Amount::X, Comparison::AtLeast, Amount::Fixed(6)),
            &sequence(&[
                choose(
                    you(),
                    matching(&Objects::DestroyedBySpell, creature()),
                    Prompt::new(Purpose::Choose)
                        .most(1)
                        .places(Place::Battlefield, Place::None),
                ),
                put_onto_battlefield(&onto_battlefield_under(those(), you())),
            ]),
        ),
    ]))])
    .card();
