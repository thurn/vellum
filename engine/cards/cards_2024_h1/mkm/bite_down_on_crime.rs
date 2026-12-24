// Generated from the card store by `just card header`: notes go below the end marker.
//! Bite Down on Crime {3}{G}
//! Sorcery
//!
//! As an additional cost to cast this spell, you may collect evidence 6. This spell costs {2} less
//! to cast if evidence was collected. (To collect evidence 6, exile cards with total mana value 6
//! or greater from your graveyard.)
//! Target creature you control gets +2/+0 until end of turn. It deals damage equal to its power to
//! target creature you don't control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static LESS: RuleChange = RuleChange::spell_costs(Players::You, Filter::Any, SpellCost::Less(2));

pub static CARD: CardDef = Printed::BiteDownOnCrime
    .casting(&[CastingOption::Evidence(6)])
    .abilities(&[
        Ability::rule_change(&LESS)
            .on_the_stack()
            .only_if(&Condition::Paid(CastingKind::Evidence)),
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
                    &[Modification::ModifyPt(2, 0)],
                    Duration::EndOfTurn,
                ),
                damage_from(
                    nth_target(0),
                    &Recipients::Permanents(nth_target(1)),
                    Amount::Power(nth_target(0)),
                ),
            ])),
    ])
    .card();
