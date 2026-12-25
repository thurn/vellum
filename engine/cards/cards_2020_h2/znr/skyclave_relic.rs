// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyclave Relic {3}
//! Artifact
//!
//! Kicker {3}
//! Indestructible
//! When this artifact enters, if it was kicked, create two tapped tokens that are copies of this
//! artifact.
//! {T}: Add one mana of any color.
// End of the generated card header.
// Provisional (unread 972dae14540f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkyclaveRelic
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Paid(CastingKind::Kicker))
            .effect(&create_copies_arriving(
                you(),
                this(),
                Amount::Fixed(2),
                None,
                &Arrival::TAPPED,
            )),
        Ability::tap_for_mana(ManaSet::any_color(1)),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::Name)])])
    .casting(&[CastingOption::Kicker {
        cost: mana("{3}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
