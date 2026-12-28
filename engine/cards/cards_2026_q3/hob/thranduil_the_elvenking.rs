// Generated from the card store by `just card header`: notes go below the end marker.
//! Thranduil, the Elvenking {2}{B}{G}{U}
//! Legendary Creature — Elf Noble, 5/6
//!
//! Thranduil has all activated abilities of all Elf cards in your graveyard.
//! Whenever another legendary Elf you control enters, draw two cards, then discard a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static LENT: Lent = Lent {
    from: LentFrom::Graveyards(Filter::All(&[
        Filter::Subtype(Subtype::Elf),
        Filter::Owned(&Players::You),
    ])),
    which: Lends::Activated,
};
const ANOTHER_LEGENDARY_ELF: Trigger = Trigger::of(
    TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Elf),
        Filter::Whose(&Players::You),
        Filter::Supertypes(Supertypes::LEGENDARY),
    ])),
);

pub static CARD: CardDef = Printed::ThranduilTheElvenking
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::Lend(&LENT)],
        }),
        Ability::triggered(&ANOTHER_LEGENDARY_ELF)
            .effect(&sequence(&[draw(you(), 2), discard(you(), 1)])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Then])])
    .card();
