// Generated from the card store by `just card header`: notes go below the end marker.
//! Beacon Bolt {1}{U}{R}
//! Sorcery
//!
//! Beacon Bolt deals damage to target creature equal to the total number of instant and sorcery
//! cards you own in exile and in your graveyard.
//! Jump-start (You may cast this card from your graveyard by discarding a card in addition to
//! paying its other costs. Then exile this card.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const INSTANT_OR_SORCERY_CARDS: Amount = Amount::Sum(
    &Amount::Count(&Objects::All {
        zone: Zone::Exile,
        filter: Filter::All(&[Filter::Owned(&Players::You), instant_or_sorcery()]),
    }),
    &Amount::Count(&cards_in(
        Zone::Graveyard,
        &Players::You,
        instant_or_sorcery(),
    )),
);
pub static CARD: CardDef = Printed::BeaconBolt
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: INSTANT_OR_SORCERY_CARDS,
        })
        .recipient_first()])
    .casting(&[CastingOption::keyed(CostKeyword::JumpStart, ManaCost::NONE)])
    .card();
