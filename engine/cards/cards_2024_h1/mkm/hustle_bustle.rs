// Generated from the card store by `just card header`: notes go below the end marker.
//! Hustle {U/R}
//! Instant
//!
//! Target creature attacks or blocks this turn if able.
//!
//! Bustle {4}{R/G}{R/G}
//! Sorcery
//!
//! Creatures you control get +2/+2 and gain trample until end of turn. You may turn a creature you
//! control face up.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Target creature attacks ... this turn if able."
static ATTACKS: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::MustAttack(target()),
    when: When::AsUsual,
};

/// "Target creature ... blocks this turn if able."
static BLOCKS: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::BlocksAnyIfAble(target()),
    when: When::AsUsual,
};

/// A creature you control that can be turned face up.
static FACE_DOWN: Objects = permanents(Filter::All(&[creature(), yours(), Filter::FaceDown]));

pub static CARD: CardDef = card_with_shape(
    Card::HustleBustle,
    PrintedShape::Hustle,
    &[
        Printed::Hustle.abilities(&[Ability::spell().target(&TargetSpec::creature()).effect(
            &sequence(&[
                change_rule(&ATTACKS, Duration::EndOfTurn),
                change_rule(&BLOCKS, Duration::EndOfTurn),
            ]),
        )]),
        Printed::Bustle.abilities(&[Ability::spell().effect(&sequence(&[
            modify(
                permanents(creature_you_control()),
                &[
                    Modification::ModifyPt(2, 2),
                    Modification::AddKeywords(Keywords::TRAMPLE),
                ],
                Duration::EndOfTurn,
            ),
            sequence(&[
                may_choose(you(), FACE_DOWN, Prompt::new(Purpose::Choose).most(1)),
                turn_face_up(those()),
            ]),
        ]))]),
    ],
);
