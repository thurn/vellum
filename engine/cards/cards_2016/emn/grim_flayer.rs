// Generated from the card store by `just card header`: notes go below the end marker.
//! Grim Flayer {B}{G}
//! Creature — Human Warrior, 2/2
//!
//! Trample
//! Whenever this creature deals combat damage to a player, surveil 3. (Look at the top three cards
//! of your library, then put any number of them into your graveyard and the rest on top of your
//! library in any order.)
//! Delirium — This creature gets +2/+2 as long as there are four or more card types among cards in
//! your graveyard.
// End of the generated card header.
// Provisional (unread 5206a40a9f52, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrimFlayer
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&surveil(you(), 3)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Distinct(Quality::CardType, &graveyard_of(&Players::You)),
                Comparison::AtLeast,
                Amount::Fixed(4),
            )),
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
    ])
    .flavor_words(&[FlavorWord::new(1, "Delirium")])
    .card();
