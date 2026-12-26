// Generated from the card store by `just card header`: notes go below the end marker.
//! Draconic Intervention {2}{R}{R}
//! Sorcery
//!
//! As an additional cost to cast this spell, exile an instant or sorcery card from your graveyard.
//! Draconic Intervention deals X damage to each non-Dragon creature, where X is the exiled card's
//! mana value. If a creature dealt damage this way would die this turn, exile it instead.
//! Exile Draconic Intervention.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DraconicIntervention
    .additional_cost(&[CostPart::exile(1, Zone::Graveyard, instant_or_sorcery())])
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::DealDamage {
            to: Recipients::Permanents(permanents(Filter::All(&[
                creature(),
                Filter::Not(&Filter::Subtype(Subtype::Dragon)),
            ]))),
            amount: Amount::ManaValue(Objects::Paid(CostAction::Exile)),
        },
        exile_instead_if_dies_this_turn(those()),
        exile(this()),
    ]))])
    .card();
