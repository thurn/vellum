// Generated from the card store by `just card header`: notes go below the end marker.
//! Hulkling, Young Avenger {2}{R}{R}
//! Legendary Creature — Kree Skrull Hero, 4/4
//!
//! Flying
//! Whenever you cast a noncreature spell, Hulkling becomes a copy of up to one other target
//! creature until end of turn, except his name is Hulkling, Young Avenger, he's 4/4, and he has
//! flying and this ability.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HulklingYoungAvenger
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature()))
            .target(
                &TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                    .other(),
            )
            .effect(&Effect::BecomeCopy {
                objects: this(),
                of: target(),
                except: Some(ExceptIx::new(0)),
                duration: Duration::EndOfTurn,
            }),
    ])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::It),
        (2, Reference::Name),
        (3, Reference::It),
        (4, Reference::It),
    ])])
    .excepts(&[CopyException(&[
        CopyChange::Name("Hulkling, Young Avenger"),
        CopyChange::PowerToughness(4, 4),
        CopyChange::AddKeywords(Keywords::FLYING),
        CopyChange::Has(GrantIx::new(0)),
    ])])
    .grants(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature()))
            .target(
                &TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                    .other(),
            )
            .effect(&Effect::BecomeCopy {
                objects: this(),
                of: target(),
                except: Some(ExceptIx::new(0)),
                duration: Duration::EndOfTurn,
            }),
    ])
    .card();
