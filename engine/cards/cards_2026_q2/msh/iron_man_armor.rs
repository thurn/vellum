// Generated from the card store by `just card header`: notes go below the end marker.
//! Iron Man Armor {3}
//! Artifact — Equipment
//!
//! When this Equipment enters, attach it to target creature you control.
//! Equipped creature gets +2/+1 and has flying.
//! {2}: If this Equipment isn't a creature, it becomes a 0/0 Construct Hero artifact creature with
//! flying and "This creature gets +1/+1 for each artifact you control" until end of turn.
//! Equip {2}
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IronManArmor
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&attach(this(), target())),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 1),
                Modification::AddKeywords(Keywords::FLYING),
            ],
        }),
        Ability::activated(Cost::mana(mana("{2}"))).effect(&if_then(
            Condition::Not(&Condition::Is(this(), Filter::Types(Types::CREATURE))),
            &modify(
                this(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(0), &Amount::Fixed(0)),
                    Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                    Modification::SetSubtype(Subtype::Construct),
                    Modification::AddSubtype(Subtype::Hero),
                    Modification::AddKeywords(Keywords::FLYING),
                    Modification::grant(0),
                ],
                Duration::EndOfTurn,
            ),
        )),
        Ability::equip(mana("{2}")),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(2).refers(&[(1, Reference::It), (2, Reference::Name)]),
    ])
    .grants(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::pt_by(
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
            ]))),
            &Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
            ]))),
            PtSigns::Plus,
        )],
    })])
    .card();
