// Generated from the card store by `just card header`: notes go below the end marker.
//! Galadriel, Light of Valinor {2}{G}{W}{U}
//! Legendary Creature — Elf Noble, 3/3
//!
//! Alliance — Whenever another creature you control enters, choose one that hasn't been chosen this
//! turn —
//! • Add {G}{G}{G}.
//! • Put a +1/+1 counter on each creature you control.
//! • Scry 2, then draw a card.
// End of the generated card header.
// Provisional (unread 842724265824, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::GaladrielLightOfValinor
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .choosing(&Modal::choose(
            ModeCount::ONE_UNCHOSEN_THIS_TURN,
            &[
                Mode::new(
                    &add_mana_of_kind(you(), ManaColor::Green, Amount::Fixed(3)),
                    &[],
                ),
                Mode::new(
                    &add_counters(
                        permanents(Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Whose(&Players::You),
                        ])),
                        CounterKind::PlusOne,
                        1,
                    ),
                    &[],
                ),
                Mode::new(&sequence(&[scry(you(), 2), draw(you(), 1)]), &[]),
            ],
        ))
        .joined(&[vellum_card::Join::Then])])
    .flavor_words(&[FlavorWord::new(0, "Alliance")])
    .card();
