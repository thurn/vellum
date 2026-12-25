// Generated from the card store by `just card header`: notes go below the end marker.
//! Raging Battle Mouse {1}{R}
//! Creature — Mouse, 2/1
//!
//! The second spell you cast each turn costs {1} less to cast.
//! Celebration — At the beginning of combat on your turn, if two or more nonland permanents entered
//! the battlefield under your control this turn, target creature you control gets +1/+1 until end
//! of turn.
// End of the generated card header.
// Provisional (unread b1796658b581, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RagingBattleMouse
    .abilities(&[
        Ability::rule_change(&RuleChange::nth_spell_costs(
            2,
            Players::You,
            Filter::Any,
            SpellCost::Less(1),
        )),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(
                    Players::You,
                    Tally::EnteredMatching(&Filter::Not(&Filter::Types(Types::LAND))),
                    Span::ThisTurn,
                ),
                Comparison::AtLeast,
                Amount::Fixed(2),
            ))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(1, 1)],
                Duration::EndOfTurn,
            )),
    ])
    .flavor_words(&[FlavorWord::new(1, "Celebration")])
    .card();
