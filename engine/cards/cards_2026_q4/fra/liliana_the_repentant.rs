// Generated from the card store by `just card header`: notes go below the end marker.
//! Liliana the Repentant {1}{B}
//! Legendary Creature — Human Warlock, 2/2
//!
//! Whenever another creature or planeswalker you control enters, mill two cards.
//! Exhaust — {5}{B}: Return target creature or planeswalker card from your graveyard to the
//! battlefield. Put a +1/+1 counter on Liliana. Activate only as a sorcery. (Activate each exhaust
//! ability only once.)
// End of the generated card header.
// Provisional (unread f6873dd766a5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::AnyOf(&[
        Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        Filter::All(&[
            Filter::Types(Types::PLANESWALKER),
            Filter::Whose(&Players::You),
        ]),
    ])),
);

pub static CARD: CardDef = Printed::LilianaTheRepentant
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&mill(you(), 2)),
        Ability::activated(Cost::mana(mana("{5}{B}")))
            .exhaust()
            .as_a_sorcery()
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::AnyOf(&[
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                    Filter::All(&[
                        Filter::Types(Types::PLANESWALKER),
                        Filter::Whose(&Players::You),
                    ]),
                ]),
            ))
            .effect(&sequence(&[
                return_to_battlefield(target()),
                add_counters(this(), CounterKind::PlusOne, 1),
            ])),
    ])
    .card();
