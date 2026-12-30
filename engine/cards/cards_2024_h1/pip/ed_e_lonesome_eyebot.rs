// Generated from the card store by `just card header`: notes go below the end marker.
//! ED-E, Lonesome Eyebot {3}
//! Legendary Artifact Creature — Robot, 2/1
//!
//! Flying
//! ED-E My Love — Whenever you attack, if the number of attacking creatures is greater than the
//! number of quest counters on ED-E, put a quest counter on it.
//! {2}, Sacrifice ED-E: Draw a card, then draw an additional card for each quest counter on ED-E.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EdELonesomeEyebot
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::attack(Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Attacking,
                ]))),
                Comparison::MoreThan,
                Amount::Counters(Objects::This, CounterKind::Quest),
            ))
            .effect(&add_counters(this(), CounterKind::Quest, 1)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::SACRIFICE])).effect(&sequence(&[
            draw(you(), 1),
            Effect::Draw {
                player: you(),
                count: Amount::Counters(Objects::This, CounterKind::Quest),
            },
        ])),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1)
            .joined(&[Join::Then])
            .says_additional_card()
            .refers(&[(1, Reference::Name)]),
    ])
    .flavor_words(&[FlavorWord::new(0, "ED-E My Love")])
    .card();
