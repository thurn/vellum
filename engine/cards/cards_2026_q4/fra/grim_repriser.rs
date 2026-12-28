// Generated from the card store by `just card header`: notes go below the end marker.
//! Grim Repriser {B}{R}
//! Creature — Zombie Bard, 2/2
//!
//! Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
//! {B}{R}: Return this card from your graveyard to the battlefield with a finality counter on it.
//! Activate only if an opponent has been dealt noncombat damage this turn. (If a creature with a
//! finality counter on it would die, exile it instead.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrimRepriser
    .abilities(&[
        Ability::prowess(),
        Ability::activated(Cost::mana(mana("{B}{R}")))
            .only_if(&Condition::Compare(
                Amount::Tally(
                    Players::EachOpponent,
                    Tally::NoncombatDamageTaken,
                    Span::ThisTurn,
                ),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .in_graveyard()
            .effect(&put_onto_battlefield(&PutOnto {
                objects: this(),
                under: None,
                tapped: false,
                linked: false,
                attacking: None,
                attacking_if: None,
                counters_if: None,
                counters: &[(CounterKind::Finality, Amount::Fixed(1))],
                changed: &[],
            })),
    ])
    .card();
