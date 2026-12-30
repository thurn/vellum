// Generated from the card store by `just card header`: notes go below the end marker.
//! Urza, Chief Artificer {3}{W}{U}{B}
//! Legendary Creature — Human Artificer, 4/5
//!
//! Affinity for artifact creatures (This spell costs {1} less to cast for each artifact creature
//! you control.)
//! Artifact creatures you control have menace.
//! At the beginning of your end step, create a 0/0 colorless Construct artifact creature token with
//! "This token gets +1/+1 for each artifact you control."
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Urza, Chief Artificer
static CONSTRUCT: CardDef = Token::ConstructTokenC00
    .abilities(&[Ability::static_ability(&LayerSpec {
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

pub static CARD: CardDef = Printed::UrzaChiefArtificer
    .abilities(&[
        Ability::affinity(&RuleChange::costs_less_for_each(&Amount::Count(
            &permanents(Filter::All(&[
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Types(Types::ARTIFACT),
                ]),
                Filter::Whose(&Players::You),
            ])),
        ))),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::MENACE)],
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&create_tokens(
            you(),
            &CONSTRUCT,
            1,
        )),
    ])
    .card()
    .creating(&[&CONSTRUCT]);
