// Generated from the card store by `just card header`: notes go below the end marker.
//! Murasa Sproutling {2}{G}
//! Creature — Plant Elemental, 3/3
//!
//! Kicker {1}{G} (You may pay an additional {1}{G} as you cast this spell.)
//! When this creature enters, if it was kicked, return target card with a kicker ability from your
//! graveyard to your hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MurasaSproutling
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Paid(CastingKind::Kicker))
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::HasKicker, Filter::Owned(&Players::You)]),
        ))
        .effect(&return_to_hand(target()))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .casting(&[CastingOption::Kicker {
        cost: mana("{1}{G}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
