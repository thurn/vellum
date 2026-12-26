// Generated from the card store by `just card header`: notes go below the end marker.
//! Grunn, the Lonely King {4}{G}{G}
//! Legendary Creature — Ape Warrior, 5/5
//!
//! Kicker {3} (You may pay an additional {3} as you cast this spell.)
//! If Grunn was kicked, it enters with five +1/+1 counters on it.
//! Whenever Grunn attacks alone, double its power and toughness until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::Subject;

pub static CARD: CardDef = Printed::GrunnTheLonelyKing
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(5),
        ))
        .only_if(&Condition::Paid(CastingKind::Kicker)),
        Ability::triggered(&Trigger::attacks_alone(Subject::This, Players::You)).effect(&modify(
            this(),
            &[Modification::MultiplyPt {
                factor: 2,
                power: true,
                toughness: true,
            }],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .casting(&[CastingOption::Kicker {
        cost: mana("{3}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
