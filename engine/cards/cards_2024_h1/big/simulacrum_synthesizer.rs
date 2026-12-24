// Generated from the card store by `just card header`: notes go below the end marker.
//! Simulacrum Synthesizer {2}{U}
//! Artifact
//!
//! When this artifact enters, scry 2.
//! Whenever another artifact you control with mana value 3 or greater enters, create a 0/0
//! colorless Construct artifact creature token with "This token gets +1/+1 for each artifact you
//! control."
// End of the generated card header.
// Phase draft 30febb7d5bda: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Simulacrum Synthesizer
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Whose(&Players::You),
        mana_value_at_least(3),
    ])),
);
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

pub static CARD: CardDef = Printed::SimulacrumSynthesizer
    .abilities(&[
        when_enters(&scry(you(), 2)),
        Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &CONSTRUCT, 1)),
    ])
    .card()
    .creating(&[&CONSTRUCT]);
