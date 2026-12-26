// Generated from the card store by `just card header`: notes go below the end marker.
//! General Marhault Elsdragon {2}{R}{G}
//! Legendary Creature — Elf Warrior, 4/4
//!
//! Whenever a creature you control becomes blocked, it gets +3/+3 until end of turn for each
//! creature blocking it.
// End of the generated card header.
// Provisional (unread 4a45773a0e3e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::BecomesBlocked { by: None },
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::GeneralMarhaultElsdragon
    .abilities(&[Ability::triggered(&TRIGGER_0).effect(&modify(
        that_card(),
        &[Modification::plus_pt_by(
            &Amount::Times(
                3,
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::InCombatWith(CombatSide::Blocking, &that_card()),
                ]))),
            ),
            &Amount::Times(
                3,
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::InCombatWith(CombatSide::Blocking, &that_card()),
                ]))),
            ),
        )],
        Duration::EndOfTurn,
    ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
