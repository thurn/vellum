// Generated from the card store by `just card header`: notes go below the end marker.
//! Taskmaster, Mercenary Mimic {2}{U}{B}
//! Legendary Creature — Human Mercenary Villain, 3/5
//!
//! Photographic Reflexes — At the beginning of your first main phase, until your next turn,
//! Taskmaster becomes a copy of up to one target creature on the battlefield or creature card in a
//! graveyard, except his name is Taskmaster, Mercenary Mimic and he's a legendary Human Mercenary
//! Villain creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TaskmasterMercenaryMimic
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::You))
            .target(&TargetSpec::up_to_one(
                TargetKind::PermanentOrGraveyardCard,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&Effect::BecomeCopy {
                objects: this(),
                of: target(),
                except: Some(ExceptIx::new(0)),
                duration: Duration::UntilYourNextTurn,
            }),
    ])
    .flavor_words(&[FlavorWord::new(0, "Photographic Reflexes")])
    .wordings(&[Wording::of(0).refers(&[
        (1, Reference::It),
        (2, Reference::Name),
        (3, Reference::It),
    ])])
    .excepts(&[CopyException(&[
        CopyChange::Name("Taskmaster, Mercenary Mimic"),
        CopyChange::WithSupertypes(Supertypes::LEGENDARY),
        CopyChange::CreatureType(Subtype::Human),
        CopyChange::AddSubtype(Subtype::Mercenary),
        CopyChange::AddSubtype(Subtype::Villain),
    ])])
    .card();
