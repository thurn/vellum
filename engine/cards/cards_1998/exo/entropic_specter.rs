// Generated from the card store by `just card header`: notes go below the end marker.
//! Entropic Specter {3}{B}{B}
//! Creature — Specter Spirit, */*
//!
//! Flying
//! As this creature enters, choose an opponent.
//! Entropic Specter's power and toughness are each equal to the number of cards in the chosen
//! player's hand.
//! Whenever this creature deals damage to a player, that player discards a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CHOSEN_HAND: Amount = Amount::Count(&Objects::InZoneOf {
    zone: Zone::Hand,
    players: &Players::Chosen,
    filter: Filter::Any,
});

pub static CARD: CardDef = Printed::EntropicSpecter
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Opponent)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(&CHOSEN_HAND, &CHOSEN_HAND)],
        }),
        Ability::triggered(&Trigger::DEALS_DAMAGE_TO_A_PLAYER).effect(&discard(that_player(), 1)),
    ])
    .card();
