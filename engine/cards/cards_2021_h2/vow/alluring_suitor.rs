// Generated from the card store by `just card header`: notes go below the end marker.
//! Alluring Suitor {2}{R}
//! Creature — Vampire, 2/3
//!
//! When you attack with exactly two creatures, transform this creature.
//!
//! Deadly Dancer
//! Creature — Vampire, 3/3
//!
//! Trample
//! When this creature transforms into Deadly Dancer, add {R}{R}. Until end of turn, you don't lose
//! this mana as steps and phases end.
//! {R}{R}: This creature and another target creature each get +1/+0 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::AlluringSuitor,
    PrintedShape::AlluringSuitor,
    &[
        Printed::AlluringSuitor.abilities(&[Ability::triggered(&Trigger::attack_with(
            Players::You,
            creature(),
            Declared::exactly(2),
        ))
        .effect(&transform(this()))]),
        Printed::DeadlyDancer
            .keywords(Keywords::TRAMPLE)
            .abilities(&[
                Ability::triggered(&Trigger::of(
                    TriggerEvent::Transforms,
                    vellum_card::Subject::This,
                ))
                .effect(&Effect::Mana(ManaGain::Kept {
                    player: Players::You,
                    color: ManaColor::Red,
                    amount: Amount::Fixed(2),
                    until: Duration::EndOfTurn,
                })),
                Ability::activated(Cost::mana(mana("{R}{R}")))
                    .target(&TargetSpec::creature().other())
                    .effect(&modify(
                        Objects::And(&Objects::This, &target()),
                        &[Modification::ModifyPt(1, 0)],
                        Duration::EndOfTurn,
                    )),
            ]),
    ],
);
