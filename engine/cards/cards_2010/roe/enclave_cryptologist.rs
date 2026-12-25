// Generated from the card store by `just card header`: notes go below the end marker.
//! Enclave Cryptologist {U}
//! Creature — Merfolk Wizard, 0/1
//!
//! Level up {1}{U} ({1}{U}: Put a level counter on this. Level up only as a sorcery.)
//! LEVEL 1-2
//! 0/1
//! {T}: Draw a card, then discard a card.
//! LEVEL 3+
//! 0/1
//! {T}: Draw a card.
// End of the generated card header.
// Provisional (unread 2d9acd360369, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EnclaveCryptologist
    .abilities(&[
        Ability::level_up(Cost::mana(mana("{1}{U}"))),
        Ability::static_ability(&LayerSpec::leveled::<1, 2>(&[
            Modification::SetBasePt(&Amount::Fixed(0), &Amount::Fixed(1)),
            Modification::grant(0),
        ])),
        Ability::static_ability(&LayerSpec::leveled_from::<3>(&[
            Modification::SetBasePt(&Amount::Fixed(0), &Amount::Fixed(1)),
            Modification::grant(1),
        ])),
    ])
    .grants(&[
        Ability::activated(Cost::TAP).effect(&sequence(&[draw(you(), 1), discard(you(), 1)])),
        Ability::activated(Cost::TAP).effect(&draw(you(), 1)),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Then])])
    .card();
