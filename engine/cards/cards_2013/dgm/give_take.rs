// Generated from the card store by `just card header`: notes go below the end marker.
//! Give {2}{G}
//! Sorcery
//!
//! Put three +1/+1 counters on target creature.
//! Fuse (You may cast one or both halves of this card from your hand.)
//!
//! Take {2}{U}
//! Sorcery
//!
//! Remove all +1/+1 counters from target creature you control. Draw that many cards.
//! Fuse (You may cast one or both halves of this card from your hand.)
// End of the generated card header.
// Provisional (unread 6e560aeda54b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::GiveTake,
    PrintedShape::Give,
    &[
        Printed::Give.abilities(&[Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::PlusOne, 3))]),
        Printed::Take.abilities(&[Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                Effect::Counters(CounterEffect::RemoveCounters {
                    objects: target(),
                    kind: Some(CounterKind::PlusOne),
                    count: Amount::Counters(target(), CounterKind::PlusOne),
                    up_to: false,
                }),
                Effect::Draw {
                    player: you(),
                    count: Amount::ThatMany,
                },
            ]))]),
        Face::fused(
            Card::GiveTake,
            &Printed::Give.abilities(&[Ability::spell()
                .target(&TargetSpec::creature())
                .effect(&add_counters(target(), CounterKind::PlusOne, 3))]),
            &Printed::Take.abilities(&[Ability::spell()
                .target(&TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                ))
                .effect(&sequence(&[
                    Effect::Counters(CounterEffect::RemoveCounters {
                        objects: target(),
                        kind: Some(CounterKind::PlusOne),
                        count: Amount::Counters(target(), CounterKind::PlusOne),
                        up_to: false,
                    }),
                    Effect::Draw {
                        player: you(),
                        count: Amount::ThatMany,
                    },
                ]))]),
            &[Ability::spell()
                .targeting(&[
                    TargetSpec::creature(),
                    TargetSpec::one(
                        TargetKind::Permanent,
                        Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                        ]),
                    ),
                ])
                .effect(&sequence(&[
                    add_counters(target(), CounterKind::PlusOne, 3),
                    Effect::Counters(CounterEffect::RemoveCounters {
                        objects: nth_target(1),
                        kind: Some(CounterKind::PlusOne),
                        count: Amount::Counters(nth_target(1), CounterKind::PlusOne),
                        up_to: false,
                    }),
                    Effect::Draw {
                        player: you(),
                        count: Amount::ThatMany,
                    },
                ]))],
        ),
    ],
);
