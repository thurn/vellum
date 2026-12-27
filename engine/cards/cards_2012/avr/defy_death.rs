// Generated from the card store by `just card header`: notes go below the end marker.
//! Defy Death {3}{W}{W}
//! Sorcery
//!
//! Return target creature card from your graveyard to the battlefield. If it's an Angel, put two
//! +1/+1 counters on it.
// End of the generated card header.
// Provisional (unread fa1e77ed4759, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DefyDeath
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            return_to_battlefield(target()),
            if_then(
                Condition::Is(those(), Filter::Subtype(Subtype::Angel)),
                &add_counters(those(), CounterKind::PlusOne, 2),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
