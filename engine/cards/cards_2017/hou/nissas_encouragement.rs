// Generated from the card store by `just card header`: notes go below the end marker.
//! Nissa's Encouragement {4}{G}
//! Sorcery
//!
//! Search your library and graveyard for a card named Forest, a card named Brambleweft Behemoth,
//! and a card named Nissa, Genesis Mage. Reveal those cards, put them into your hand, then shuffle.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static NAMED: [Filter; 3] = [
    Filter::Named("Forest"),
    Filter::Named("Brambleweft Behemoth"),
    Filter::Named("Nissa, Genesis Mage"),
];

pub static CARD: CardDef = Printed::NissasEncouragement
    .abilities(&[Ability::spell().effect(&Effect::SearchZones {
        searcher: Players::You,
        owner: &you(),
        zones: &[Zone::Library, Zone::Graveyard],
        filter: Filter::AnyOf(&NAMED),
        count: Amount::Fixed(3),
        found: Found::OneOfEach(PutTo::Hand { reveal: true }),
        either: false,
    })])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card();
