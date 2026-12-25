// Generated from the card store by `just card header`: notes go below the end marker.
//! Palantír of Orthanc {3}
//! Legendary Artifact
//!
//! At the beginning of your end step, put an influence counter on Palantír of Orthanc and scry 2.
//! Then target opponent may have you draw a card. If that player doesn't, you mill X cards, where X
//! is the number of influence counters on Palantír of Orthanc, and that player loses life equal to
//! the total mana value of those cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::PalantirOfOrthanc
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                add_counters(this(), CounterKind::Influence, 1),
                scry(you(), 2),
                may(target_player(), &draw(you(), 1)),
                if_then(
                    Condition::Not(&Condition::Did),
                    &sequence(&[
                        Effect::Mill {
                            player: you(),
                            count: Amount::Counters(this(), CounterKind::Influence),
                        },
                        Effect::LoseLife {
                            player: target_player(),
                            amount: Amount::ManaValue(those()),
                        },
                    ]),
                ),
            ])),
    ])
    .card();
