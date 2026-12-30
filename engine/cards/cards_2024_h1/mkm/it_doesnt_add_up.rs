// Generated from the card store by `just card header`: notes go below the end marker.
//! It Doesn't Add Up {3}{B}{B}
//! Instant
//!
//! Return target creature card from your graveyard to the battlefield. Suspect it. (It has menace
//! and can't block.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ItDoesntAddUp
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            return_to_battlefield(target()),
            Effect::Keyword(&KeywordEffect::Designation(DesignationEffect::Suspect(
                those(),
            ))),
        ]))])
    .card();
