// Generated from the card store by `just card header`: notes go below the end marker.
//! Shipbreaker Kraken {4}{U}{U}
//! Creature — Kraken, 6/6
//!
//! {6}{U}{U}: Monstrosity 4. (If this creature isn't monstrous, put four +1/+1 counters on it and
//! it becomes monstrous.)
//! When this creature becomes monstrous, tap up to four target creatures. Those creatures don't
//! untap during their controllers' untap steps for as long as you control this creature.
// End of the generated card header.
// Provisional (unread c619fb5b8cfc, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShipbreakerKraken
    .abilities(&[
        Ability::activated(Cost::mana(mana("{6}{U}{U}"))).effect(&monstrosity(4)),
        Ability::triggered(&Trigger::BECOMES_MONSTROUS)
            .target(&TargetSpec::up_to(
                4,
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&sequence(&[
                Effect::Tap(target()),
                change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::UntapInUntapStep(target()),
                        when: When::Never,
                    },
                    Duration::WhileSource(SourceBound::YOU_CONTROL),
                ),
            ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card();
