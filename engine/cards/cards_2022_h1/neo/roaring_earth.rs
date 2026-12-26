// Generated from the card store by `just card header`: notes go below the end marker.
//! Roaring Earth {1}{G}
//! Enchantment
//!
//! Landfall — Whenever a land you control enters, put a +1/+1 counter on target creature or Vehicle
//! you control.
//! Channel — {X}{G}{G}, Discard this card: Put X +1/+1 counters on target land you control. It
//! becomes a 0/0 green Spirit creature with haste. It's still a land.
// End of the generated card header.
// Provisional (unread dd0d05dd0bd3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::RoaringEarth
    .abilities(&[
        Ability::triggered(&TRIGGER_0)
            .landfall()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                    Filter::All(&[
                        Filter::Subtype(Subtype::Vehicle),
                        Filter::Whose(&Players::You),
                    ]),
                ]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::channel(mana("{X}{G}{G}"))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                Effect::AddCounters {
                    objects: target(),
                    kind: CounterKind::PlusOne,
                    count: Amount::X,
                },
                modify(
                    target(),
                    &[
                        Modification::SetBasePt(&Amount::Fixed(0), &Amount::Fixed(0)),
                        Modification::SetColors(Colors::GREEN),
                        Modification::AddKeywords(Keywords::HASTE),
                        Modification::AddTypes(Types::CREATURE),
                        Modification::AddSubtype(Subtype::Spirit),
                    ],
                    Duration::Indefinite,
                ),
                modify(
                    target(),
                    &[Modification::AddTypes(Types::LAND)],
                    Duration::Indefinite,
                ),
            ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
