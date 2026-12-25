// Generated from the card store by `just card header`: notes go below the end marker.
//! Dark Petition {3}{B}{B}
//! Sorcery
//!
//! Search your library for a card, put that card into your hand, then shuffle.
//! Spell mastery — If there are two or more instant and/or sorcery cards in your graveyard, add
//! {B}{B}{B}.
// End of the generated card header.
// Provisional (unread 8ea3e21c065b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DarkPetition
    .abilities(&[Ability::spell().effect(&sequence(&[
        search(you(), Filter::Any, Found::ToHand),
        if_then(
            Condition::Compare(
                Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Types(Types::INSTANT.union(Types::SORCERY)),
                )),
                Comparison::AtLeast,
                Amount::Fixed(2),
            ),
            &add_mana_of_kind(you(), ManaColor::Black, Amount::Fixed(3)),
        ),
    ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .flavor_words(&[FlavorWord::last(0, "Spell mastery")])
    .card();
