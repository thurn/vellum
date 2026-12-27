// Generated from the card store by `just card header`: notes go below the end marker.
//! Salvage Titan {4}{B}{B}
//! Artifact Creature — Golem, 6/4
//!
//! You may sacrifice three artifacts rather than pay this spell's mana cost.
//! Exile three artifact cards from your graveyard: Return this card from your graveyard to your
//! hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SalvageTitan
    .casting(&[CastingOption::alternative(
        ManaCost::NONE,
        &[CostPart::sacrifice_n(Filter::Types(Types::ARTIFACT), 3)],
    )])
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::exile(
        3,
        Zone::Graveyard,
        Filter::Types(Types::ARTIFACT),
    )]))
    .in_graveyard()
    .effect(&return_to_hand(this()))])
    .card();
