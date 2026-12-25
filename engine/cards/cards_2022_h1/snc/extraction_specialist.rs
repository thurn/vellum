// Generated from the card store by `just card header`: notes go below the end marker.
//! Extraction Specialist {2}{W}
//! Creature — Human Rogue, 3/2
//!
//! Lifelink
//! When this creature enters, return target creature card with mana value 2 or less from your
//! graveyard to the battlefield. That creature can't attack or block for as long as you control
//! this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExtractionSpecialist
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                mana_value_at_most(2),
            ]),
        ))
        .effect(&sequence(&[
            return_to_battlefield(target()),
            sequence(&[
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::Attack(those()),
                        when: When::Never,
                    },
                    Duration::WhileSource(SourceBound::YOU_CONTROL),
                ),
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::Block(those()),
                        when: When::Never,
                    },
                    Duration::WhileSource(SourceBound::YOU_CONTROL),
                ),
            ]),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
