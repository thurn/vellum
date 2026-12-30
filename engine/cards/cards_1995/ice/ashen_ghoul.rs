// Generated from the card store by `just card header`: notes go below the end marker.
//! Ashen Ghoul {3}{B}
//! Creature — Zombie, 3/1
//!
//! Haste
//! {B}: Return this card from your graveyard to the battlefield. Activate only during your upkeep
//! and only if three or more creature cards are above this card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const BURIED: Condition =
    Condition::CardsAboveInGraveyard(Objects::This, &Filter::Types(Types::CREATURE), 3);

pub static CARD: CardDef = Printed::AshenGhoul
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::activated(Cost::mana(mana("{B}")))
        .in_graveyard()
        .during_your_upkeep()
        .only_if(&BURIED)
        .effect(&return_to_battlefield(this()))])
    .card();
