// Generated from the card store by `just card header`: notes go below the end marker.
//! Bortuk Bonerattle {4}{B}{G}
//! Legendary Creature — Troll Shaman, 4/4
//!
//! Domain — When Bortuk Bonerattle enters, if you cast it, choose target creature card in your
//! graveyard. Return that card to the battlefield if its mana value is less than or equal to the
//! number of basic land types among lands you control. Otherwise, put it into your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DOMAIN: Amount = Amount::Distinct(
    Quality::BasicLandType,
    &permanents(Filter::All(&[land(), yours()])),
);

pub static CARD: CardDef = Printed::BortukBonerattle
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Cast(Objects::This))
        .target(&TargetSpec::graveyard_card(Filter::All(&[
            creature(),
            yours(),
        ])))
        .effect(&Effect::If {
            condition: Condition::Compare(Amount::ManaValue(target()), Comparison::AtMost, DOMAIN),
            then: &return_to_battlefield(target()),
            otherwise: Some(&return_to_hand(target())),
        })
        .domain()])
    .card();
