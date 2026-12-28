// Generated from the card store by `just card header`: notes go below the end marker.
//! Infernal Kirin {2}{B}{B}
//! Legendary Creature — Kirin Spirit, 3/3
//!
//! Flying
//! Whenever you cast a Spirit or Arcane spell, target player reveals their hand and discards all
//! cards with that spell's mana value.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InfernalKirin
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Spirit),
            Filter::Subtype(Subtype::Arcane),
        ]),
    ))
    .target(&TargetSpec::player())
    .effect(&sequence(&[
        reveal(hand_of(&target_player())),
        discard_cards(cards_in(
            Zone::Hand,
            &target_player(),
            Filter::stat(
                Stat::ManaValue,
                Comparison::Equal,
                StatValue::Amount(&Amount::ManaValue(Objects::TriggeredOn)),
            ),
        )),
    ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Spell))])])
    .card();
