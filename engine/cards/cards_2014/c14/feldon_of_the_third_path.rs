// Generated from the card store by `just card header`: notes go below the end marker.
//! Feldon of the Third Path {1}{R}{R}
//! Legendary Creature — Human Artificer, 2/3
//!
//! {2}{R}, {T}: Create a token that's a copy of target creature card in your graveyard, except it's
//! an artifact in addition to its other types. It gains haste. Sacrifice it at the beginning of the
//! next end step.
// End of the generated card header.
// Provisional (unread f82b9d3bb707, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FeldonOfTheThirdPath
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{R}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                create_copy_except(you(), target(), ExceptIx::new(0)),
                modify(
                    those(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::Indefinite,
                ),
                delay_with(1, those()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .excepts(&[CopyException(&[CopyChange::AddCardTypes(Types::ARTIFACT)])])
    .card();
