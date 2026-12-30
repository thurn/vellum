// Generated from the card store by `just card header`: notes go below the end marker.
//! Concord with the Kami {3}{G}
//! Enchantment
//!
//! At the beginning of your end step, choose one or more —
//! • Put a +1/+1 counter on target creature with a counter on it.
//! • Draw a card if you control an enchanted creature.
//! • Create a 1/1 colorless Spirit creature token if you control an equipped creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SPIRIT: CardDef = Token::SpiritToken.card();

pub static CARD: CardDef = Printed::ConcordWithTheKami
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).choosing(&Modal::choose(
            ModeCount::range(1, 3),
            &[
                Mode::new(
                    &add_counters(target(), CounterKind::PlusOne, 1),
                    &[TargetSpec::permanent(Filter::All(&[
                        creature(),
                        with_any_counter(),
                    ]))],
                ),
                Mode::new(
                    &if_then(
                        Condition::Compare(
                            Amount::Count(&permanents(Filter::All(&[
                                creature(),
                                yours(),
                                Filter::Enchanted { ours: false },
                            ]))),
                            Comparison::AtLeast,
                            Amount::Fixed(1),
                        ),
                        &draw(you(), 1),
                    ),
                    &[],
                ),
                Mode::new(
                    &if_then(
                        Condition::Compare(
                            Amount::Count(&permanents(Filter::All(&[
                                creature(),
                                yours(),
                                Filter::Equipped,
                            ]))),
                            Comparison::AtLeast,
                            Amount::Fixed(1),
                        ),
                        &create_tokens(you(), &SPIRIT, 1),
                    ),
                    &[],
                ),
            ],
        )),
    ])
    .card()
    .creating(&[&SPIRIT]);
