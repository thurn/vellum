// Generated from the card store by `just card header`: notes go below the end marker.
//! Eerie Interlude {2}{W}
//! Instant
//!
//! Exile any number of target creatures you control. Return those cards to the battlefield under
//! their owner's control at the beginning of the next end step.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EerieInterlude
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::up_to(
                u8::MAX,
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[exile(target()), delay_with(1, those())])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_battlefield(carried_object())),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card();
