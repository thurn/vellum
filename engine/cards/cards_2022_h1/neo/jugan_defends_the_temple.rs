// Generated from the card store by `just card header`: notes go below the end marker.
//! Jugan Defends the Temple {2}{G}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter.)
//! I — Create a 1/1 green Human Monk creature token with "{T}: Add {G}."
//! II — Put a +1/+1 counter on each of up to two target creatures.
//! III — Exile this Saga, then return it to the battlefield transformed under your control.
//!
//! Remnant of the Rising Star
//! Enchantment Creature — Dragon Spirit, 2/2
//!
//! Flying
//! Whenever another creature you control enters, you may pay {X}. When you do, put X +1/+1 counters
//! on that creature.
//! As long as you control five or more modified creatures, this creature gets +5/+5 and has
//! trample. (Equipment, Auras you control, and counters are modifications.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

pub static MONK: CardDef = Token::HumanMonkToken
    .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))])
    .card();

pub static CARD: CardDef = card_with_shape(
    Card::JuganDefendsTheTemple,
    PrintedShape::JuganDefendsTheTemple,
    &[
        Printed::JuganDefendsTheTemple.abilities(&[
            Ability::chapter(1).effect(&create_tokens(you(), &MONK, 1)),
            Ability::chapter(2)
                .target(&TargetSpec::up_to(
                    2,
                    TargetKind::Permanent,
                    Filter::Types(Types::CREATURE),
                ))
                .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
            Ability::chapter(3).effect(&sequence(&[
                exile(this()),
                return_transformed_under(those(), you()),
            ])),
        ]),
        Printed::RemnantOfTheRisingStar
            .keywords(Keywords::FLYING)
            .abilities(&[
                Ability::triggered(&Trigger::of(
                    TriggerEvent::Enters,
                    Subject::Another(Filter::All(&[creature(), yours()])),
                ))
                .effect(&sequence(&[
                    may_pay(you(), mana("{X}")),
                    Effect::Reflexive {
                        condition: Some(if_you_do()),
                        ability: AbilityIx::new(1),
                        carrying: Some(&Amount::ThatMany),
                        object: Some(&Objects::TriggeredOn),
                    },
                ])),
                Ability::triggered(&Trigger::REFLEXIVE).effect(&Effect::AddCounters {
                    objects: Objects::Carried,
                    kind: CounterKind::PlusOne,
                    count: Amount::Carried,
                }),
                Ability::static_ability(&LayerSpec {
                    affected: Objects::This,
                    condition: Some(Condition::Compare(
                        Amount::Count(&permanents(Filter::All(&[
                            creature(),
                            yours(),
                            Filter::Modified,
                        ]))),
                        Comparison::AtLeast,
                        Amount::Fixed(5),
                    )),
                    modifications: &[
                        Modification::ModifyPt(5, 5),
                        Modification::AddKeywords(Keywords::TRAMPLE),
                    ],
                }),
            ]),
    ],
)
.creating(&[&MONK]);
