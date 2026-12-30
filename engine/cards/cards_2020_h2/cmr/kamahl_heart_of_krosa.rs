// Generated from the card store by `just card header`: notes go below the end marker.
//! Kamahl, Heart of Krosa {6}{G}{G}
//! Legendary Creature — Human Druid, 5/5
//!
//! At the beginning of combat on your turn, creatures you control get +3/+3 and gain trample until
//! end of turn.
//! {1}{G}: Until end of turn, target land you control becomes a 1/1 Elemental creature with
//! vigilance, indestructible, and haste. It's still a land.
//! Partner (You can have two commanders if both have partner.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KamahlHeartOfKrosa
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                &[
                    Modification::ModifyPt(3, 3),
                    Modification::AddKeywords(Keywords::TRAMPLE),
                ],
                Duration::EndOfTurn,
            ),
        ),
        Ability::activated(Cost::mana(mana("{1}{G}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[
                        Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(1)),
                        Modification::AddKeywords(
                            Keywords::VIGILANCE
                                .union(Keywords::INDESTRUCTIBLE)
                                .union(Keywords::HASTE),
                        ),
                        Modification::AddTypes(Types::CREATURE),
                        Modification::AddSubtype(Subtype::Elemental),
                    ],
                    Duration::EndOfTurn,
                ),
                modify(
                    target(),
                    &[Modification::AddTypes(Types::LAND)],
                    Duration::EndOfTurn,
                ),
            ])),
        Ability::commander_keyword(CommanderKeyword::Partner),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::It)])])
    .card();
