// Generated from the card store by `just card header`: notes go below the end marker.
//! Packsong Pup {1}{G}
//! Creature — Wolf, 1/1
//!
//! At the beginning of combat on your turn, if you control another Wolf or Werewolf, put a +1/+1
//! counter on this creature.
//! When this creature dies, you gain life equal to its power.
// End of the generated card header.
// Provisional (unread 2dafff962fda, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PacksongPup
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&Objects::Other(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::AnyOf(&[
                            Filter::Subtype(Subtype::Wolf),
                            Filter::Subtype(Subtype::Werewolf),
                        ]),
                        Filter::Whose(&Players::You),
                    ]),
                })),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::triggered(&Trigger::DIES).effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Power(Objects::This),
        }),
    ])
    .card();
