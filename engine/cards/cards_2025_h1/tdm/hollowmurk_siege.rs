// Generated from the card store by `just card header`: notes go below the end marker.
//! Hollowmurk Siege {B}{G}
//! Enchantment
//!
//! As this enchantment enters, choose Sultai or Abzan.
//! • Sultai — Whenever a counter is put on a creature you control, draw a card. This ability
//! triggers only once each turn.
//! • Abzan — Whenever you attack, put a +1/+1 counter on target attacking creature. It gains menace
//! until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::HollowmurkSiege
    .anchors(&["Sultai", "Abzan"])
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Anchor)),
        Ability::triggered(
            &const {
                Trigger::counters_put(
                    None,
                    Subject::A(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ])),
                )
            },
        )
        .effect(&draw(you(), 1))
        .triggers_once_each_turn()
        .anchored(0),
        Ability::triggered(&Trigger::attack(Players::You))
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Attacking,
            ])))
            .effect(&sequence(&[
                add_counters(target(), CounterKind::PlusOne, 1),
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::MENACE)],
                    Duration::EndOfTurn,
                ),
            ]))
            .anchored(1),
    ])
    .card();
