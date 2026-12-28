// Generated from the card store by `just card header`: notes go below the end marker.
//! Doom's Time Platform {4}
//! Artifact
//!
//! Whenever you attack, exile target nonland card from your graveyard with two time counters on it.
//! If it doesn't have suspend, it gains suspend. (At the beginning of your upkeep, remove a time
//! counter. When the last is removed, you may cast it without paying its mana cost. If it's a
//! creature, it has haste.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DoomsTimePlatform
    .abilities(&[Ability::triggered(&Trigger::attack(Players::You))
        .target(&TargetSpec::graveyard_card(Filter::All(&[
            nonland(),
            Filter::Whose(&Players::You),
        ])))
        .effect(&sequence(&[
            exile(target()),
            add_counters(those(), CounterKind::Time, 2),
            Effect::Keyword(&KeywordEffect::GainSuspend(those())),
        ]))])
    .card();
