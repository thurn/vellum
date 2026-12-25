// Generated from the card store by `just card header`: notes go below the end marker.
//! Urza, Prince of Kroog {2}{W}{U}
//! Legendary Creature — Human Artificer, 2/3
//!
//! Artifact creatures you control get +2/+2.
//! {6}: Create a token that's a copy of target artifact you control, except it's a 1/1 Soldier
//! creature in addition to its other types.
// End of the generated card header.
// Provisional (unread 6d72594ddb62, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UrzaPrinceOfKroog
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(2, 2)],
        }),
        Ability::activated(Cost::mana(mana("{6}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
            ))
            .effect(&create_copy_except(you(), target(), ExceptIx::new(0))),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .excepts(&[CopyException(&[
        CopyChange::PowerToughness(1, 1),
        CopyChange::AddSubtype(Subtype::Soldier),
        CopyChange::AddCardTypes(Types::CREATURE),
    ])])
    .card();
