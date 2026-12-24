// Generated from the card store by `just card header`: notes go below the end marker.
//! Chishiro, the Shattered Blade {2}{R}{G}
//! Legendary Creature — Snake Samurai, 4/4
//!
//! Whenever an Aura or Equipment you control enters, create a 2/2 red Spirit creature token with
//! menace.
//! At the beginning of your end step, put a +1/+1 counter on each modified creature you control.
//! (Equipment, Auras you control, and counters are modifications.)
// End of the generated card header.
// Provisional (unread 4ba6282ac3b5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Chishiro, the Shattered Blade
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::AnyOf(&[
        Filter::All(&[Filter::Subtype(Subtype::Aura), Filter::Whose(&Players::You)]),
        Filter::All(&[
            Filter::Subtype(Subtype::Equipment),
            Filter::Whose(&Players::You),
        ]),
    ])),
);
static SPIRIT: CardDef = Token::SpiritTokenR22.keywords(Keywords::MENACE).card();

pub static CARD: CardDef = Printed::ChishiroTheShatteredBlade
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &SPIRIT, 1)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&add_counters(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Modified,
            ])),
            CounterKind::PlusOne,
            1,
        )),
    ])
    .card()
    .creating(&[&SPIRIT]);
