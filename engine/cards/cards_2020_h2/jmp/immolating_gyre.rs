// Generated from the card store by `just card header`: notes go below the end marker.
//! Immolating Gyre {4}{R}{R}
//! Sorcery
//!
//! Immolating Gyre deals X damage to each creature and planeswalker you don't control, where X is
//! the number of instant and sorcery cards in your graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ImmolatingGyre
    .abilities(&[Ability::spell().where_x().effect(&Effect::DealDamage {
        to: Recipients::Permanents(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
            Filter::Not(&Filter::Whose(&Players::You)),
        ]))),
        amount: Amount::Count(&cards_in(
            Zone::Graveyard,
            &Players::You,
            instant_or_sorcery(),
        )),
    })])
    .card();
