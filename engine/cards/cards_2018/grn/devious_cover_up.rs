// Generated from the card store by `just card header`: notes go below the end marker.
//! Devious Cover-Up {2}{U}{U}
//! Instant
//!
//! Counter target spell. If that spell is countered this way, exile it instead of putting it into
//! its owner's graveyard. You may shuffle up to four target cards from your graveyard into your
//! library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeviousCoverUp
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::spell(),
            TargetSpec::up_to(
                4,
                TargetKind::GraveyardCard,
                Filter::Whose(&Players::You),
            ),
        ])
        .effect(&sequence(&[
            counter_and_exile(target()),
            may(you(), &shuffle_into(you(), nth_target(1))),
        ]))])
    .card();
