// Generated from the card store by `just card header`: notes go below the end marker.
//! Perpetual Timepiece {2}
//! Artifact
//!
//! {T}: Mill two cards. (Put the top two cards of your library into your graveyard.)
//! {2}, Exile this artifact: Shuffle any number of target cards from your graveyard into your
//! library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PerpetualTimepiece
    .abilities(&[
        Ability::activated(Cost::TAP).effect(&mill(you(), 2)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::EXILE]))
            .target(&TargetSpec::up_to(
                u8::MAX,
                TargetKind::GraveyardCard,
                Filter::Whose(&Players::You),
            ))
            .effect(&shuffle_into(you(), target())),
    ])
    .card();
