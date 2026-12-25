// Generated from the card store by `just card header`: notes go below the end marker.
//! Sister Repentia {3}{W}{B}
//! Creature — Human Warrior, 5/1
//!
//! Martyrdom — When this creature dies, you gain 2 life and draw two cards.
//! Miracle {W}{B} (You may cast this card for its miracle cost when you draw it if it's the first
//! card you drew this turn.)
// End of the generated card header.
// Provisional (unread 96daba878b75, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SisterRepentia
    .abilities(&[
        Ability::triggered(&Trigger::DIES)
            .effect(&sequence(&[gain_life(you(), 2), draw(you(), 2)])),
        Ability::miracle(),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .flavor_words(&[FlavorWord::new(0, "Martyrdom")])
    .casting(&[CastingOption::Miracle(mana("{W}{B}"))])
    .card();
