// Generated from the card store by `just card header`: notes go below the end marker.
//! Edgar, Ancient Bloodlord {W}{B}
//! Legendary Creature — Vampire Noble, 2/3
//!
//! Whenever another creature or planeswalker you control dies, you gain 1 life.
//! {2}, Sacrifice another creature or planeswalker: Put a +1/+1 counter on Edgar. He gains menace
//! until end of turn. (He can't be blocked except by two or more creatures.)
// End of the generated card header.
// Provisional (unread 49e0a15df545, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::Another(Filter::AnyOf(&[
        Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        Filter::All(&[
            Filter::Types(Types::PLANESWALKER),
            Filter::Whose(&Players::You),
        ]),
    ])),
);

pub static CARD: CardDef = Printed::EdgarAncientBloodlord
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&gain_life(you(), 1)),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::sacrifice_another(Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ]))],
        ))
        .effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            modify(
                this(),
                &[Modification::AddKeywords(Keywords::MENACE)],
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
