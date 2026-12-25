// Generated from the card store by `just card header`: notes go below the end marker.
//! Graveyard Shift {4}{B}
//! Sorcery
//!
//! This spell has flash as long as there are five or more mana values among cards in your
//! graveyard.
//! Return target creature card from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const GRAVEYARD: Objects = cards_in(Zone::Graveyard, &Players::You, Filter::Any);

static FIVE_MANA_VALUES: Condition = Condition::Compare(
    Amount::Distinct(Quality::ManaValue, &GRAVEYARD),
    Comparison::AtLeast,
    Amount::Fixed(5),
);

pub static CARD: CardDef = Printed::GraveyardShift
    .flash_if(&FIVE_MANA_VALUES)
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&return_to_battlefield(target()))])
    .card();
