// Generated from the card store by `just card header`: notes go below the end marker.
//! Frodo, Sauron's Bane {W}
//! Legendary Creature — Halfling Citizen, 1/2
//!
//! {W/B}{W/B}: If Frodo is a Citizen, it becomes a Halfling Scout with base power and toughness 2/3
//! and lifelink.
//! {B}{B}{B}: If Frodo is a Scout, it becomes a Halfling Rogue with "Whenever this creature deals
//! combat damage to a player, that player loses the game if the Ring has tempted you four or more
//! times this game. Otherwise, the Ring tempts you."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SCOUT: [Modification; 4] = [
    Modification::SetSubtype(Subtype::Halfling),
    Modification::AddSubtype(Subtype::Scout),
    Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(3)),
    Modification::AddKeywords(Keywords::LIFELINK),
];

static ROGUE: [Modification; 3] = [
    Modification::SetSubtype(Subtype::Halfling),
    Modification::AddSubtype(Subtype::Rogue),
    Modification::grant(0),
];

pub static CARD: CardDef = Printed::FrodoSauronsBane
    .abilities(&[
        Ability::activated(Cost::mana(mana("{W/B}{W/B}"))).effect(&if_then(
            Condition::Is(this(), Filter::Subtype(Subtype::Citizen)),
            &modify(this(), &SCOUT, Duration::Indefinite),
        )),
        Ability::activated(Cost::mana(mana("{B}{B}{B}"))).effect(&if_then(
            Condition::Is(this(), Filter::Subtype(Subtype::Scout)),
            &modify(this(), &ROGUE, Duration::Indefinite),
        )),
    ])
    .grants(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&if_else(
            Condition::RingTempted {
                players: Players::You,
                at_least: 4,
            },
            &lose_game(that_player()),
            &ring_tempts(you()),
        )),
    ])
    .card()
    .creating(&crate::designations::RING_LEVELS);
