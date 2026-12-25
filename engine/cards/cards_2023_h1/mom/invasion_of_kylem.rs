// Generated from the card store by `just card header`: notes go below the end marker.
//! Invasion of Kylem {2}{R}{W}
//! Battle — Siege, defense 5
//!
//! (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's
//! defeated, exile it, then cast it transformed.)
//! When this Siege enters, up to two target creatures each get +2/+0 and gain vigilance and haste
//! until end of turn.
//!
//! Valor's Reach Tag Team
//! Sorcery
//!
//! Create two 3/2 red and white Warrior creature tokens with "Whenever this token and at least one
//! other creature token attack, put a +1/+1 counter on this token."
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Invasion of Kylem // Valor's Reach Tag Team
static WARRIOR: CardDef = Token::WarriorToken
    .abilities(&[Ability::triggered(&Trigger::attacks_with_other(
        vellum_card::Subject::This,
        &Filter::All(&[Filter::Types(Types::CREATURE), Filter::Token]),
        Players::You,
    ))
    .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .card();

pub static CARD: CardDef = card_with_shape(
    Card::InvasionOfKylem,
    PrintedShape::InvasionOfKylem,
    &[
        Printed::InvasionOfKylem.abilities(&[
            Ability::siege(),
            Ability::triggered(&Trigger::ENTERS)
                .target(&TargetSpec::up_to(
                    2,
                    TargetKind::Permanent,
                    Filter::Types(Types::CREATURE),
                ))
                .effect(&modify(
                    target(),
                    &[
                        Modification::ModifyPt(2, 0),
                        Modification::AddKeywords(Keywords::VIGILANCE.union(Keywords::HASTE)),
                    ],
                    Duration::EndOfTurn,
                )),
        ]),
        Printed::ValorsReachTagTeam.abilities(&[Ability::spell().effect(&create_tokens(
            you(),
            &WARRIOR,
            2,
        ))]),
    ],
)
.creating(&[&WARRIOR]);
