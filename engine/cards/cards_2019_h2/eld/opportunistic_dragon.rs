// Generated from the card store by `just card header`: notes go below the end marker.
//! Opportunistic Dragon {2}{R}{R}
//! Creature — Dragon, 4/3
//!
//! Flying
//! When this creature enters, choose target Human or artifact an opponent controls. For as long as
//! this creature remains on the battlefield, gain control of that permanent, it loses all
//! abilities, and it can't attack or block.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OpportunisticDragon
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::All(&[
                    Filter::Subtype(Subtype::Human),
                    Filter::Whose(&Players::EachOpponent),
                ]),
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ]),
        ))
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::Control],
                Duration::WhileSource(SourceBound::REMAINS),
            ),
            modify(
                target(),
                &[Modification::LoseAllAbilities],
                Duration::WhileSource(SourceBound::REMAINS),
            ),
            sequence(&[
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::Attack(target()),
                        when: When::Never,
                    },
                    Duration::WhileSource(SourceBound::REMAINS),
                ),
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::Block(target()),
                        when: When::Never,
                    },
                    Duration::WhileSource(SourceBound::REMAINS),
                ),
            ]),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And]).refers(&[
        (1, Reference::Name),
        (2, Reference::That(ReferenceNoun::Permanent)),
        (3, Reference::It),
        (4, Reference::It),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
