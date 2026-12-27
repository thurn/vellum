// Generated from the card store by `just card header`: notes go below the end marker.
//! Fearsome Awakening {4}{B}
//! Sorcery
//!
//! Return target creature card from your graveyard to the battlefield. If it's a Dragon, put two
//! +1/+1 counters on it.
// End of the generated card header.
// Provisional (unread 18da96cfe118, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FearsomeAwakening
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            return_to_battlefield(target()),
            if_then(
                Condition::Is(those(), Filter::Subtype(Subtype::Dragon)),
                &add_counters(those(), CounterKind::PlusOne, 2),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
