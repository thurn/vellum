// Generated from the card store by `just card header`: notes go below the end marker.
//! Beloved Beggar {1}{W}
//! Creature — Human Peasant, 0/4
//!
//! Disturb {4}{W}{W} (You may cast this card from your graveyard transformed for its disturb cost.)
//!
//! Generous Soul
//! Creature — Spirit, 4/4
//!
//! Flying, vigilance
//! If Generous Soul would be put into a graveyard from anywhere, exile it instead.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::BelovedBeggar,
    PrintedShape::BelovedBeggar,
    &[
        Printed::BelovedBeggar.casting(&[CastingOption::Disturb(mana("{4}{W}{W}"))]),
        Printed::GenerousSoul
            .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
            .abilities(&[Ability::replacing(&Replacement::put_into(
                &Filter::Named("Generous Soul"),
                Zone::Graveyard,
                Zone::Exile,
            ))])
            .casting(&[CastingOption::Disturb(mana("{4}{W}{W}"))]),
    ],
);
