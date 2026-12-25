// Generated from the card store by `just card header`: notes go below the end marker.
//! Docent of Perfection {3}{U}{U}
//! Creature — Insect Horror, 5/4
//!
//! Flying
//! Whenever you cast an instant or sorcery spell, create a 1/1 blue Human Wizard creature token.
//! Then if you control three or more Wizards, transform this creature.
//!
//! Final Iteration
//! Creature — Eldrazi Insect, 6/5
//!
//! Flying
//! Wizards you control get +2/+1 and have flying.
//! Whenever you cast an instant or sorcery spell, create a 1/1 blue Human Wizard creature token.
// End of the generated card header.
// Provisional (unread ed892377f68f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Docent of Perfection // Final Iteration
static HUMAN_WIZARD: CardDef = Token::HumanWizardToken.card();

pub static CARD: CardDef = card_with_shape(
    Card::DocentOfPerfection,
    PrintedShape::DocentOfPerfection,
    &[
        Printed::DocentOfPerfection
            .keywords(Keywords::FLYING)
            .abilities(&[
                Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery())).effect(
                    &sequence(&[
                        create_tokens(you(), &HUMAN_WIZARD, 1),
                        if_then(
                            Condition::Compare(
                                Amount::Count(&permanents(Filter::All(&[
                                    Filter::Subtype(Subtype::Wizard),
                                    Filter::Whose(&Players::You),
                                    Filter::InZone(Zone::Battlefield),
                                ]))),
                                Comparison::AtLeast,
                                Amount::Fixed(3),
                            ),
                            &transform(this()),
                        ),
                    ]),
                ),
            ])
            .wordings(&[Wording::of(0).joined(&[Join::StopThen])]),
        Printed::FinalIteration
            .keywords(Keywords::FLYING)
            .abilities(&[
                Ability::static_ability(&LayerSpec {
                    affected: permanents(Filter::All(&[
                        Filter::Whose(&Players::You),
                        Filter::Subtype(Subtype::Wizard),
                    ])),
                    condition: None,
                    modifications: &[
                        Modification::ModifyPt(2, 1),
                        Modification::AddKeywords(Keywords::FLYING),
                    ],
                }),
                Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()))
                    .effect(&create_tokens(you(), &HUMAN_WIZARD, 1)),
            ]),
    ],
)
.creating(&[&HUMAN_WIZARD]);
