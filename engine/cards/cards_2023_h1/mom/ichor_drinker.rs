// Generated from the card store by `just card header`: notes go below the end marker.
//! Ichor Drinker {B}
//! Creature — Phyrexian Vampire, 1/1
//!
//! Lifelink
//! {B}, Exile this card from your graveyard: Incubate 2. Activate only as a sorcery. (Create an
//! Incubator token with two +1/+1 counters on it and "{2}: Transform this token." It transforms
//! into a 0/0 Phyrexian artifact creature.)
// End of the generated card header.
// Provisional (unread 8ac2dc69b5dc, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IchorDrinker
    .keywords(Keywords::LIFELINK)
    .abilities(&[
        Ability::activated(Cost::of(mana("{B}"), &[CostPart::This(CostAction::Exile)]))
            .as_a_sorcery()
            .in_graveyard()
            .effect(&Effect::Keyword(&crate::tokens::incubate(Amount::Fixed(2)))),
    ])
    .card()
    .creating(&[&crate::tokens::INCUBATOR]);
