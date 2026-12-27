// Generated from the card store by `just card header`: notes go below the end marker.
//! Break Through the Line {1}{R}
//! Enchantment
//!
//! {R}: Target creature with power 2 or less gains haste until end of turn and can't be blocked
//! this turn.
// End of the generated card header.
// Provisional (unread a7d83638a8bd, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BreakThroughTheLine
    .abilities(&[Ability::activated(Cost::mana(mana("{R}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), power_at_most(2)]),
        ))
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::HASTE)],
                Duration::EndOfTurn,
            ),
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BeBlocked(target()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::AndShared])])
    .card();
