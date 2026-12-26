// Generated from the card store by `just card header`: notes go below the end marker.
//! Orah, Skyclave Hierophant {2}{W}{B}
//! Legendary Creature — Kor Cleric, 3/3
//!
//! Lifelink
//! Whenever Orah or another Cleric you control dies, return target Cleric card with lesser mana
//! value from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::{Subject, TriggerEvent};

const YOUR_CLERIC: Filter = Filter::All(&[Filter::Subtype(Subtype::Cleric), yours()]);

/// "Target Cleric card with lesser mana value from your graveyard".
const LESSER_CLERIC: TargetSpec = TargetSpec::graveyard_card(Filter::All(&[
    Filter::Subtype(Subtype::Cleric),
    yours(),
    Filter::stat(
        Stat::ManaValue,
        Comparison::LessThan,
        StatValue::Amount(&Amount::ManaValue(Objects::TriggeredOn)),
    ),
]));

pub static CARD: CardDef = Printed::OrahSkyclaveHierophant
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::triggered(
        &const { Trigger::of(TriggerEvent::Dies, Subject::ThisOr(YOUR_CLERIC)) },
    )
    .target(&LESSER_CLERIC)
    .effect(&return_to_battlefield(target()))])
    .card();
