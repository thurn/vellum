// Generated from the card store by `just card header`: notes go below the end marker.
//! Vindictive Triumph {W}{B}{B}
//! Instant
//!
//! Exile target creature or planeswalker. If that permanent's mana value was 3 or less, return it
//! to the battlefield tapped under your control. Exile it at the beginning of the next end step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VindictiveTriumph
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::PLANESWALKER),
                ]),
            ))
            .effect(&sequence(&[
                exile(target()),
                if_then(
                    Condition::Compare(
                        Amount::ManaValue(target()),
                        Comparison::AtMost,
                        Amount::Fixed(3),
                    ),
                    &sequence(&[
                        put_onto_battlefield(&PutOnto {
                            tapped: true,
                            ..onto_battlefield_under(those(), you())
                        }),
                        delay_with(1, those()),
                    ]),
                ),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&exile(carried_object())),
    ])
    .card();
