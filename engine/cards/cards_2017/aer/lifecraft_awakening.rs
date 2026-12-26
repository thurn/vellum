// Generated from the card store by `just card header`: notes go below the end marker.
//! Lifecraft Awakening {X}{G}
//! Instant
//!
//! Put X +1/+1 counters on target artifact you control. If it isn't a creature or Vehicle, it
//! becomes a 0/0 Construct artifact creature.
// End of the generated card header.
// Provisional (unread a2b6567664c4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::LifecraftAwakening
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            Effect::AddCounters {
                objects: target(),
                kind: CounterKind::PlusOne,
                count: Amount::X,
            },
            if_then(
                Condition::Not(&Condition::Is(
                    Objects::Target(SpecIx::new(0)),
                    Filter::AnyOf(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Subtype(Subtype::Vehicle),
                    ]),
                )),
                &modify(
                    target(),
                    &[
                        Modification::SetBasePt(&Amount::Fixed(0), &Amount::Fixed(0)),
                        Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                        Modification::SetSubtype(Subtype::Construct),
                    ],
                    Duration::Indefinite,
                ),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
