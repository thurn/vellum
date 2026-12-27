// Generated from the card store by `just card header`: notes go below the end marker.
//! Armed {1}{R}
//! Sorcery
//!
//! Target creature gets +1/+1 and gains double strike until end of turn.
//! Fuse (You may cast one or both halves of this card from your hand.)
//!
//! Dangerous {3}{G}
//! Sorcery
//!
//! All creatures able to block target creature this turn do so.
//! Fuse (You may cast one or both halves of this card from your hand.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURE: TargetSpec = TargetSpec::creature();
const PUMP: Effect = modify(
    target(),
    &[
        Modification::ModifyPt(1, 1),
        Modification::AddKeywords(Keywords::DOUBLE_STRIKE),
    ],
    Duration::EndOfTurn,
);
const fn must_block(attacker: Objects) -> RuleChange {
    RuleChange {
        players: Players::You,
        what: Governed::MustBlock(attacker),
        when: When::AsUsual,
    }
}
const FIRST_LURES: RuleChange = must_block(target());
const SECOND_LURES: RuleChange = must_block(nth_target(1));
const BLOCK: Effect = change_rule(&FIRST_LURES, Duration::EndOfTurn);
const BLOCK_SECOND: Effect = change_rule(&SECOND_LURES, Duration::EndOfTurn);
const ARMED: Face = Printed::Armed.abilities(&[Ability::spell().target(&CREATURE).effect(&PUMP)]);
const DANGEROUS: Face =
    Printed::Dangerous.abilities(&[Ability::spell().target(&CREATURE).effect(&BLOCK)]);

pub static CARD: CardDef = card_with_shape(
    Card::ArmedDangerous,
    PrintedShape::Armed,
    &[
        ARMED,
        DANGEROUS,
        Face::fused(
            Card::ArmedDangerous,
            &ARMED,
            &DANGEROUS,
            &[Ability::spell()
                .targeting(&[CREATURE, CREATURE])
                .effect(&sequence(&[PUMP, BLOCK_SECOND]))],
        ),
    ],
);
