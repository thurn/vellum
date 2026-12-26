// Generated from the card store by `just card header`: notes go below the end marker.
//! Blackbloom Rogue {2}{B}
//! Creature — Human Rogue, 2/3
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! This creature gets +3/+0 as long as an opponent has eight or more cards in their graveyard.
//!
//! Blackbloom Bog
//! Land
//!
//! This land enters tapped.
//! {T}: Add {B}.
// End of the generated card header.
// Provisional (unread eea11addd7f1, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::BlackbloomRogue,
    PrintedShape::BlackbloomRogue,
    &[
        Printed::BlackbloomRogue
            .keywords(Keywords::MENACE)
            .abilities(&[Ability::static_ability(&LayerSpec {
                affected: Objects::This,
                condition: Some(Condition::Compare(
                    Amount::Most(
                        Players::EachOpponent,
                        &Amount::Count(&graveyard_of(&Players::You)),
                    ),
                    Comparison::AtLeast,
                    Amount::Fixed(8),
                )),
                modifications: &[Modification::ModifyPt(3, 0)],
            })]),
        Printed::BlackbloomBog.abilities(&[
            Ability::replacing(&Replacement::ENTERS_TAPPED),
            Ability::tap_for_mana(ManaSet::one(ManaColor::Black)),
        ]),
    ],
);
