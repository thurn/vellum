// Generated from the card store by `just card header`: notes go below the end marker.
//! Crown of Empires {2}
//! Artifact
//!
//! {3}, {T}: Tap target creature. Gain control of that creature instead if you control artifacts
//! named Scepter of Empires and Throne of Empires.
// End of the generated card header.
// Provisional (unread c7a393aab2d5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrownOfEmpires
    .abilities(
        &[Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&if_else(
                Condition::All(&[
                    Condition::Compare(
                        Amount::Count(&permanents(Filter::All(&[
                            Filter::Types(Types::ARTIFACT),
                            Filter::Whose(&Players::You),
                            Filter::InZone(Zone::Battlefield),
                            Filter::Named("Scepter of Empires"),
                        ]))),
                        Comparison::AtLeast,
                        Amount::Fixed(1),
                    ),
                    Condition::Compare(
                        Amount::Count(&permanents(Filter::All(&[
                            Filter::Types(Types::ARTIFACT),
                            Filter::Whose(&Players::You),
                            Filter::InZone(Zone::Battlefield),
                            Filter::Named("Throne of Empires"),
                        ]))),
                        Comparison::AtLeast,
                        Amount::Fixed(1),
                    ),
                ]),
                &modify(target(), &[Modification::Control], Duration::Indefinite),
                &Effect::Tap(target()),
            ))],
    )
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .flavor_words(&[FlavorWord::instead_last(0, "")])
    .card();
