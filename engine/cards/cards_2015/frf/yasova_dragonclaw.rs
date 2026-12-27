// Generated from the card store by `just card header`: notes go below the end marker.
//! Yasova Dragonclaw {2}{G}
//! Legendary Creature — Human Warrior, 4/2
//!
//! Trample
//! At the beginning of combat on your turn, you may pay {1}{U/R}{U/R}. If you do, gain control of
//! target creature an opponent controls with power less than Yasova Dragonclaw's power until end of
//! turn, untap that creature, and it gains haste until end of turn.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Target creature an opponent controls with power less than Yasova Dragonclaw's power".
const WEAKER: TargetSpec = TargetSpec::permanent(Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Whose(&Players::EachOpponent),
    Filter::stat(Stat::Power, Comparison::LessThan, StatValue::SourcePower),
]));

pub static CARD: CardDef = Printed::YasovaDragonclaw
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&WEAKER)
            .effect(&sequence(&[
                may_pay(you(), mana("{1}{U/R}{U/R}")),
                if_then(
                    if_you_do(),
                    &sequence(&[
                        modify(target(), &[Modification::Control], Duration::EndOfTurn),
                        Effect::Untap(target()),
                        modify(
                            target(),
                            &[Modification::AddKeywords(Keywords::HASTE)],
                            Duration::EndOfTurn,
                        ),
                    ]),
                ),
            ])),
    ])
    .card();
