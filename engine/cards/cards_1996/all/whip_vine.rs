// Generated from the card store by `just card header`: notes go below the end marker.
//! Whip Vine {2}{G}
//! Creature — Plant Wall, 1/4
//!
//! Defender; reach (This creature can block creatures with flying.)
//! You may choose not to untap this creature during your untap step.
//! {T}: Tap target creature with flying blocked by this creature. That creature doesn't untap
//! during its controller's untap step for as long as this creature remains tapped.
// End of the generated card header.
// Provisional (unread d4f6847097b3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WhipVine
    .keywords(Keywords::DEFENDER.union(Keywords::REACH))
    .abilities(&[
        Ability::rule_change(&MAY_STAY_TAPPED),
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Keywords(Keywords::FLYING),
                    Filter::InCombatWith(CombatSide::BlockedBy, &this()),
                ]),
            ))
            .effect(&sequence(&[
                Effect::Tap(target()),
                Effect::ChangeRule {
                    rule: &RuleChange {
                        players: Players::You,
                        what: Governed::UntapInUntapStep(target()),
                        when: When::Never,
                    },
                    duration: Duration::WhileSource(SourceBound::TAPPED),
                },
            ])),
    ])
    .wordings(&[Wording::of(1).refers(&[
        (1, Reference::That(ReferenceNoun::Creature)),
        (2, Reference::It),
        (3, Reference::Name),
    ])])
    .card();
