// Generated from the card store by `just card header`: notes go below the end marker.
//! Gimli, Mournful Avenger {1}{R}{G}
//! Legendary Creature — Dwarf Warrior, 3/2
//!
//! Gimli has indestructible as long as two or more creatures died under your control this turn.
//! Whenever another creature you control dies, put a +1/+1 counter on Gimli. When this ability
//! resolves for the third time this turn, Gimli fights up to one target creature you don't control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const TWO_DIED: Condition = Condition::Compare(
    Amount::Tally(Players::You, Tally::CreaturesDied, Span::ThisTurn),
    Comparison::AtLeast,
    Amount::Fixed(2),
);

const ANOTHER_OF_YOURS_DIES: Trigger = Trigger::of(
    TriggerEvent::Dies,
    Subject::Another(Filter::All(&[creature(), yours()])),
);

pub static CARD: CardDef = Printed::GimliMournfulAvenger
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(TWO_DIED),
            modifications: &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
        }),
        Ability::triggered(&ANOTHER_OF_YOURS_DIES).effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            if_then(
                Condition::Compare(
                    Amount::TimesResolvedThisTurn,
                    Comparison::Equal,
                    Amount::Fixed(3),
                ),
                &reflexive_always(2),
            ),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[creature(), Filter::Not(&Filter::Whose(&Players::You))]),
            ))
            .effect(&fight(this(), target())),
    ])
    .card();
