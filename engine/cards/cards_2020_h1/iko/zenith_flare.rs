// Generated from the card store by `just card header`: notes go below the end marker.
//! Zenith Flare {2}{R}{W}
//! Instant
//!
//! Zenith Flare deals X damage to any target and you gain X life, where X is the number of cards
//! with a cycling ability in your graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

const CYCLING_CARDS: Amount = Amount::Count(&cards_in(
    Zone::Graveyard,
    &Players::You,
    Filter::HasCycling,
));

pub static CARD: CardDef = Printed::ZenithFlare
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: CYCLING_CARDS,
            },
            Effect::GainLife {
                player: you(),
                amount: CYCLING_CARDS,
            },
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
