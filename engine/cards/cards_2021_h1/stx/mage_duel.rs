// Generated from the card store by `just card header`: notes go below the end marker.
//! Mage Duel {2}{G}
//! Sorcery
//!
//! This spell costs {2} less to cast if you've cast another instant or sorcery spell this turn.
//! Target creature you control gets +1/+2 until end of turn. Then it fights target creature you
//! don't control. (Each deals damage equal to its power to the other.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ANOTHER_INSTANT_OR_SORCERY: Condition = Condition::Compare(
    Amount::Tally(
        Players::You,
        Tally::InstantsAndSorceriesCast,
        Span::ThisTurn,
    ),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::MageDuel
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(2),
        ))
        .on_the_stack()
        .only_if(&ANOTHER_INSTANT_OR_SORCERY),
        Ability::spell()
            .targeting(&[
                TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                ),
                TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Not(&Filter::Whose(&Players::You)),
                    ]),
                ),
            ])
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::ModifyPt(1, 2)],
                    Duration::EndOfTurn,
                ),
                fight(nth_target(0), nth_target(1)),
            ])),
    ])
    .wordings(&[Wording::of(1)
        .joined(&[Join::StopThen])
        .refers(&[(0, Reference::It)])])
    .card();
