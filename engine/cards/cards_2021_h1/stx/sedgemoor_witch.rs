// Generated from the card store by `just card header`: notes go below the end marker.
//! Sedgemoor Witch {2}{B}
//! Creature — Human Warlock, 3/2
//!
//! Menace
//! Ward—Pay 3 life. (Whenever this creature becomes the target of a spell or ability an opponent
//! controls, counter it unless that player pays 3 life.)
//! Magecraft — Whenever you cast or copy an instant or sorcery spell, create a 1/1 black and green
//! Pest creature token with "When this token dies, you gain 1 life."
// End of the generated card header.
// Provisional (unread 3fe8ded4fd80, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Sedgemoor Witch
static PEST: CardDef = Token::PestToken
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&gain_life(you(), 1))])
    .card();

pub static CARD: CardDef = Printed::SedgemoorWitch
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::ward(Cost::of_parts(&[CostPart::Life(3)])),
        Ability::triggered(&const { Trigger::casts_or_copies(Players::You, instant_or_sorcery()) })
            .magecraft()
            .effect(&create_tokens(you(), &PEST, 1)),
    ])
    .card()
    .creating(&[&PEST]);
