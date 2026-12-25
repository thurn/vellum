// Generated from the card store by `just card header`: notes go below the end marker.
//! Stallion of Ashmouth {3}{B}
//! Creature — Nightmare Horse, 3/3
//!
//! Delirium — {1}{B}: This creature gets +1/+1 until end of turn. Activate only if there are four
//! or more card types among cards in your graveyard.
// End of the generated card header.
// Provisional (unread ad1f2a43ed66, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StallionOfAshmouth
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{B}")))
        .only_if(&Condition::Compare(
            Amount::Distinct(Quality::CardType, &graveyard_of(&Players::You)),
            Comparison::AtLeast,
            Amount::Fixed(4),
        ))
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))])
    .flavor_words(&[FlavorWord::new(0, "Delirium")])
    .card();
