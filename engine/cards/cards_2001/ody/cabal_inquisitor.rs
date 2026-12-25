// Generated from the card store by `just card header`: notes go below the end marker.
//! Cabal Inquisitor {1}{B}
//! Creature — Human Minion, 1/1
//!
//! Threshold — {1}{B}, {T}, Exile two cards from your graveyard: Target player discards a card.
//! Activate only as a sorcery and only if there are seven or more cards in your graveyard.
// End of the generated card header.
// Provisional (unread 13d5ab4dddb0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CabalInquisitor
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{B}"),
        &[
            CostPart::TAP,
            CostPart::exile(2, Zone::Graveyard, Filter::Any),
        ],
    ))
    .only_if(&Condition::Compare(
        Amount::Count(&graveyard_of(&Players::You)),
        Comparison::AtLeast,
        Amount::Fixed(7),
    ))
    .as_a_sorcery()
    .target(&TargetSpec::player())
    .effect(&discard(target_player(), 1))])
    .flavor_words(&[FlavorWord::new(0, "Threshold")])
    .card();
