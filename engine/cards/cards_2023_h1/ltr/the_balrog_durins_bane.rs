// Generated from the card store by `just card header`: notes go below the end marker.
//! The Balrog, Durin's Bane {5}{B}{R}
//! Legendary Creature — Avatar Demon, 7/5
//!
//! This spell costs {1} less to cast for each permanent sacrificed this turn.
//! Haste
//! The Balrog can't be blocked except by legendary creatures.
//! When The Balrog dies, destroy target artifact or creature an opponent controls.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SACRIFICED: Amount = Amount::Tally(
    Players::EachPlayer,
    Tally::PermanentsSacrificed,
    Span::ThisTurn,
);

pub static CARD: CardDef = Printed::TheBalrogDurinsBane
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessBy(&SACRIFICED),
        ))
        .on_the_stack(),
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::OnlyMatching(&Filter::Supertypes(Supertypes::LEGENDARY)),
        )),
        Ability::triggered(&Trigger::DIES)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::AnyOf(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Types(Types::CREATURE),
                    ]),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&destroy(target())),
    ])
    .card();
