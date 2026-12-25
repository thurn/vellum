// Generated from the card store by `just card header`: notes go below the end marker.
//! Territorial Witchstalker {1}{G}
//! Creature — Wolf, 2/3
//!
//! Defender
//! At the beginning of combat on your turn, if you control a creature with power 4 or greater, this
//! creature gets +1/+0 until end of turn and can attack this turn as though it didn't have
//! defender.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ATTACKS_ANYWAY: RuleChange = attack_despite_defender(Objects::This);

pub static CARD: CardDef = Printed::TerritorialWitchstalker
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    creature(),
                    yours(),
                    power_at_least(4),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&sequence(&[
                modify(this(), &[Modification::ModifyPt(1, 0)], Duration::EndOfTurn),
                change_rule(&ATTACKS_ANYWAY, Duration::EndOfTurn),
            ])),
    ])
    .card();
