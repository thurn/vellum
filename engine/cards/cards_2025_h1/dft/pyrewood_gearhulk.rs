// Generated from the card store by `just card header`: notes go below the end marker.
//! Pyrewood Gearhulk {2}{R}{R}{G}{G}
//! Artifact Creature — Construct, 7/7
//!
//! Vigilance, menace
//! When this creature enters, other creatures you control get +2/+2 and gain vigilance and menace
//! until end of turn. Damage can't be prevented this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PyrewoodGearhulk
    .keywords(Keywords::MENACE.union(Keywords::VIGILANCE))
    .abilities(&[when_enters(&sequence(&[
        modify(
            Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::VIGILANCE.union(Keywords::MENACE)),
            ],
            Duration::EndOfTurn,
        ),
        change_rule(
            &RuleChange {
                players: Players::EachPlayer,
                what: Governed::PreventDamage { combat_only: false },
                when: When::Never,
            },
            Duration::EndOfTurn,
        ),
    ]))])
    .card();
