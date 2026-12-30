// Generated from the card store by `just card header`: notes go below the end marker.
//! Myojin of Towering Might {5}{G}{G}{G}
//! Legendary Creature — Spirit, 8/8
//!
//! Myojin of Towering Might enters with an indestructible counter on it if you cast it from your
//! hand.
//! Remove an indestructible counter from Myojin of Towering Might: Distribute eight +1/+1 counters
//! among any number of target creatures you control. They gain trample until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MyojinOfToweringMight
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Indestructible,
            &Amount::Fixed(1),
        ))
        .only_if(&Condition::CastFrom(Objects::This, Zone::Hand)),
        Ability::activated(Cost::of_parts(&[CostPart::remove(
            CounterKind::Indestructible,
        )]))
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            )
            .range(0, 8),
        )
        .effect(&sequence(&[
            distribute_counters(CounterKind::PlusOne, 8),
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::TRAMPLE)],
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
