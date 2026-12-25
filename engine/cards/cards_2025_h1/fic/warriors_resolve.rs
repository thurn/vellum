// Generated from the card store by `just card header`: notes go below the end marker.
//! Warrior's Resolve {2}{W}
//! Enchantment
//!
//! Creatures you control have training. (Whenever a creature you control attacks with another
//! creature with greater power, put a +1/+1 counter on the creature with lesser power.)
//! At the beginning of your end step, if you control a creature with a +1/+1 counter on it that
//! attacked this turn, draw a card.
// End of the generated card header.
// Provisional (unread 706a2b6356c9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WarriorsResolve
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                        with_counter(CounterKind::PlusOne),
                        Filter::AttackedThisTurn,
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&draw(you(), 1)),
    ])
    .grants(&[Ability::TRAINING])
    .card();
