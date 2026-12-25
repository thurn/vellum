// Generated from the card store by `just card header`: notes go below the end marker.
//! Creakwood Safewright {1}{B}
//! Creature — Elf Warrior, 5/5
//!
//! This creature enters with three -1/-1 counters on it.
//! At the beginning of your end step, if there is an Elf card in your graveyard and this creature
//! has a -1/-1 counter on it, remove a -1/-1 counter from this creature.
// End of the generated card header.
// Provisional (unread ac0a43f38936, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CreakwoodSafewright
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::MinusOne,
            &Amount::Fixed(3),
        )),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::All(&[
                Condition::Compare(
                    Amount::Count(&cards_in(
                        Zone::Graveyard,
                        &Players::You,
                        Filter::Subtype(Subtype::Elf),
                    )),
                    Comparison::AtLeast,
                    Amount::Fixed(1),
                ),
                Condition::Is(Objects::This, with_counter(CounterKind::MinusOne)),
            ]))
            .effect(&remove_counters(this(), CounterKind::MinusOne, 1)),
    ])
    .card();
