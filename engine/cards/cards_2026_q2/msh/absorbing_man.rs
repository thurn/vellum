// Generated from the card store by `just card header`: notes go below the end marker.
//! Absorbing Man {1}{G}{U}
//! Legendary Creature — Human Villain, 4/4
//!
//! Vigilance
//! At the beginning of your first main phase, until your next turn, Absorbing Man becomes a copy of
//! up to one target artifact, non-Aura enchantment, or land, except his name is Absorbing Man, he's
//! a legendary 4/4 Human Villain creature in addition to his other types, and he has vigilance.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AbsorbingMan
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::You))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::All(&[
                        Filter::Types(Types::ENCHANTMENT),
                        Filter::Not(&Filter::Subtype(Subtype::Aura)),
                    ]),
                    Filter::Types(Types::LAND),
                ]),
            ))
            .effect(&Effect::BecomeCopy {
                objects: this(),
                of: target(),
                except: Some(ExceptIx::new(0)),
                duration: Duration::UntilYourNextTurn,
            }),
    ])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::It),
        (2, Reference::Name),
        (3, Reference::It),
        (4, Reference::It),
        (5, Reference::It),
    ])])
    .excepts(&[CopyException(&[
        CopyChange::Name("Absorbing Man"),
        CopyChange::PowerToughness(4, 4),
        CopyChange::WithSupertypes(Supertypes::LEGENDARY),
        CopyChange::AddSubtype(Subtype::Human),
        CopyChange::AddSubtype(Subtype::Villain),
        CopyChange::AddCardTypes(Types::CREATURE),
        CopyChange::AddKeywords(Keywords::VIGILANCE),
    ])])
    .card();
