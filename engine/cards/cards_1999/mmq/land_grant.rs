// Generated from the card store by `just card header`: notes go below the end marker.
//! Land Grant {1}{G}
//! Sorcery
//!
//! If you have no land cards in hand, you may reveal your hand rather than pay this spell's mana
//! cost.
//! Search your library for a Forest card, reveal that card, put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "If you have no land cards in hand".
const NO_LANDS: Condition = Condition::Compare(
    Amount::Count(&cards_in(Zone::Hand, &Players::You, land())),
    Comparison::Equal,
    Amount::Fixed(0),
);

pub static CARD: CardDef = Printed::LandGrant
    .casting(&[CastingOption::alternative_if(
        &NO_LANDS,
        ManaCost::NONE,
        &[CostPart::RevealHand],
    )])
    .abilities(&[Ability::spell().effect(&search(
        you(),
        Filter::Subtype(Subtype::Forest),
        Found::RevealToHand,
    ))])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::That(ReferenceNoun::Card)),
        (1, Reference::It),
    ])])
    .card();
