// Generated from the card store by `just card header`: notes go below the end marker.
//! Hot Pursuit {1}{R}
//! Enchantment
//!
//! When this enchantment enters, suspect target creature an opponent controls. As long as this
//! enchantment remains on the battlefield, that creature is also goaded.
//! At the beginning of combat on your turn, if two or more players have lost the game, gain control
//! of all goaded and/or suspected creatures until end of turn. Untap them. They gain haste until
//! end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const PURSUED: Objects = permanents(Filter::All(&[
    creature(),
    Filter::AnyOf(&[Filter::Goaded, Filter::Suspected]),
]));

pub static CARD: CardDef = Printed::HotPursuit
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                Filter::Whose(&Players::EachOpponent),
            ])))
            .effect(&sequence(&[
                Effect::Keyword(&KeywordEffect::Designation(DesignationEffect::Suspect(
                    target(),
                ))),
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::GoadedMatching(target()),
                        when: When::AsUsual,
                    },
                    Duration::WhileSource(SourceBound::REMAINS),
                ),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .only_if(&Condition::Compare(
                Amount::PlayersLost,
                Comparison::AtLeast,
                Amount::Fixed(2),
            ))
            .effect(&sequence(&[
                modify(PURSUED, &[Modification::Control], Duration::EndOfTurn),
                Effect::Untap(those()),
                modify(
                    those(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::EndOfTurn,
                ),
            ])),
    ])
    .card();
