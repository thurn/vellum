// Generated from the card store by `just card header`: notes go below the end marker.
//! The Everforger {6}
//! Legendary Artifact Creature — Construct, 4/5
//!
//! Rulebreaker — A deck with this commander can have artifact creature and Equipment cards of any
//! color identity and any basic land cards.
//! Whenever you cast an artifact creature or Equipment spell, you may copy that spell. Do this only
//! once each turn. (The copy becomes a token.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::casts(
    Players::You,
    const {
        Filter::AnyOf(&[
            Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
            ]),
            Filter::Subtype(Subtype::Equipment),
        ])
    },
);

pub static CARD: CardDef = Printed::TheEverforger
    .abilities(&[
        Ability::commander_keyword(CommanderKeyword::Rulebreaker(
            Rulebreaker::ArtifactCreaturesAndEquipmentAndBasicLands,
        )),
        Ability::triggered(&TRIGGER_0)
            .do_only_once_each_turn()
            .effect(&may(
                you(),
                &copy_spell_keeping_targets(Objects::TriggeredOn),
            )),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::That(ReferenceNoun::Spell))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
