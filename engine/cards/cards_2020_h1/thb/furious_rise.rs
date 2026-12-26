// Generated from the card store by `just card header`: notes go below the end marker.
//! Furious Rise {2}{R}
//! Enchantment
//!
//! At the beginning of your end step, if you control a creature with power 4 or greater, exile the
//! top card of your library. You may play that card until you exile another card with this
//! enchantment.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FuriousRise
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    creature(),
                    yours(),
                    power_at_least(4),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&sequence(&[
                exile_linked(top_of_library(&you(), 1)),
                permit_cast(
                    you(),
                    those(),
                    Duration::UntilAnotherExiledWithThis,
                    CastTerms::PLAIN.played(),
                ),
            ])),
    ])
    .card();
