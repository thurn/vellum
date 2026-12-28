// Generated from the card store by `just card header`: notes go below the end marker.
//! Temporal Tribulation {2}{U}
//! Instant
//!
//! Exile two target permanents you control. Return those cards to the battlefield under their
//! owner's control at the beginning of the next end step.
//! Flashback {5}{U} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TemporalTribulation
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::exactly(
                2,
                TargetKind::Permanent,
                Filter::Whose(&Players::You),
            ))
            .effect(&sequence(&[exile(target()), delay_with(1, those())])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_battlefield(carried_object())),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .casting(&[CastingOption::Flashback {
        cost: mana("{5}{U}"),
        parts: &[],
    }])
    .card();
