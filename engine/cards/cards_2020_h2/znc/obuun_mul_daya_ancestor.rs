// Generated from the card store by `just card header`: notes go below the end marker.
//! Obuun, Mul Daya Ancestor {1}{R}{G}{W}
//! Legendary Creature — Elf Spirit, 3/3
//!
//! At the beginning of combat on your turn, up to one target land you control becomes an X/X
//! Elemental creature with trample and haste until end of turn, where X is Obuun's power. It's
//! still a land.
//! Landfall — Whenever a land you control enters, put a +1/+1 counter on target creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ObuunMulDayaAncestor
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .where_x()
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[
                        Modification::SetBasePt(
                            &Amount::Power(Objects::This),
                            &Amount::Power(Objects::This),
                        ),
                        Modification::AddKeywords(Keywords::TRAMPLE.union(Keywords::HASTE)),
                        Modification::AddTypes(Types::CREATURE),
                        Modification::AddSubtype(Subtype::Elemental),
                    ],
                    Duration::EndOfTurn,
                ),
                modify(
                    target(),
                    &[Modification::AddTypes(Types::LAND)],
                    Duration::EndOfTurn,
                ),
            ])),
        Ability::triggered(&TRIGGER_0)
            .landfall()
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
