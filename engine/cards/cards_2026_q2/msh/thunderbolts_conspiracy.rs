// Generated from the card store by `just card header`: notes go below the end marker.
//! Thunderbolts Conspiracy {3}{B}
//! Enchantment
//!
//! Flash
//! Whenever a Villain you control dies, return it to the battlefield under its owner's control with
//! a finality counter on it. That creature is a Hero in addition to its other types. (If a creature
//! with a finality counter on it would die, exile it instead.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Villain),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::ThunderboltsConspiracy
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&put_onto_battlefield(&PutOnto {
            counters: &[(CounterKind::Finality, Amount::Fixed(1))],
            changed: &[Modification::AddSubtype(Subtype::Hero)],
            ..onto_battlefield(Objects::TriggeredOnIn(Zone::Graveyard))
        })),
    ])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::It),
        (3, Reference::That(ReferenceNoun::Creature)),
        (4, Reference::It),
    ])])
    .card();
