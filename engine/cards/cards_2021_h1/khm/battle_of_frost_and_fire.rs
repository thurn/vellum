// Generated from the card store by `just card header`: notes go below the end marker.
//! Battle of Frost and Fire {3}{U}{R}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — This Saga deals 4 damage to each non-Giant creature and each planeswalker.
//! II — Scry 3.
//! III — Whenever you cast a spell with mana value 5 or greater this turn, draw two cards, then
//! discard a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static NOT_GIANTS_AND_PLANESWALKERS: Recipients =
    Recipients::Permanents(permanents(Filter::AnyOf(&[
        Filter::All(&[creature(), Filter::Not(&Filter::Subtype(Subtype::Giant))]),
        Filter::Types(Types::PLANESWALKER),
    ])));

pub static CARD: CardDef =
    Printed::BattleOfFrostAndFire
        .abilities(&[
            Ability::chapter(1).effect(&damage_from(
                this(),
                &NOT_GIANTS_AND_PLANESWALKERS,
                Amount::Fixed(4),
            )),
            Ability::chapter(2).effect(&scry(you(), 3)),
            Ability::chapter(3).effect(&grant_trigger(3)),
            Ability::triggered(
                &const {
                    Trigger::casts(Players::You, mana_value_at_least(5)).until(Duration::EndOfTurn)
                },
            )
            .effect(&sequence(&[draw(you(), 2), discard(you(), 1)])),
        ])
        .wordings(&[Wording::of(1).joined(&[Join::Then])])
        .card();
