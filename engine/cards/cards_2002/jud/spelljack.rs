// Generated from the card store by `just card header`: notes go below the end marker.
//! Spelljack {3}{U}{U}{U}
//! Instant
//!
//! Counter target spell. If that spell is countered this way, exile it instead of putting it into
//! its owner's graveyard. You may play it without paying its mana cost for as long as it remains
//! exiled. (If it has X in its mana cost, X is 0.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Spelljack
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            counter_and_exile(target()),
            permit_cast(
                you(),
                those(),
                Duration::Indefinite,
                CastTerms::FREE.played(),
            ),
        ]))])
    .card();
