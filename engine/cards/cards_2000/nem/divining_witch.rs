// Generated from the card store by `just card header`: notes go below the end marker.
//! Divining Witch {1}{B}
//! Creature — Human Spellshaper, 1/1
//!
//! {1}{B}, {T}, Discard a card: Choose a card name. Exile the top six cards of your library, then
//! reveal cards from the top of your library until you reveal a card with the chosen name. Put that
//! card into your hand and exile all other cards revealed this way.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DiviningWitch
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{B}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .effect(&sequence(&[
        choose_value(you(), ChosenKind::CardName),
        exile(top_of_library(&you(), 6)),
        reveal_until_then(
            you(),
            Filter::Chosen(ChosenKind::CardName),
            &Revealed {
                found: PutTo::Hand { reveal: false },
                rest: LibraryRest::Exile,
                matches: 1,
            },
        ),
    ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop, Join::Then, Join::Stop, Join::And])
        .refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card();
