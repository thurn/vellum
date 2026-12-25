// Generated from the card store by `just card header`: notes go below the end marker.
//! Geist of the Lonely Vigil {1}{W}
//! Creature — Spirit Cleric, 2/3
//!
//! Defender, flying
//! Delirium — This creature can attack as though it didn't have defender as long as there are four
//! or more card types among cards in your graveyard.
// End of the generated card header.
// Provisional (unread 624365ef6127, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GeistOfTheLonelyVigil
    .keywords(Keywords::DEFENDER.union(Keywords::FLYING))
    .abilities(&[
        Ability::rule_change(&attack_despite_defender(Objects::This)).only_if(&Condition::Compare(
            Amount::Distinct(Quality::CardType, &graveyard_of(&Players::You)),
            Comparison::AtLeast,
            Amount::Fixed(4),
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .flavor_words(&[FlavorWord::new(0, "Delirium")])
    .card();
