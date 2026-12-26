// Generated from the card store by `just card header`: notes go below the end marker.
//! Marchesa's Smuggler {U}{R}
//! Creature — Human Rogue, 1/1
//!
//! Dethrone (Whenever this creature attacks the player with the most life or tied for most life,
//! put a +1/+1 counter on it.)
//! {1}{U}{R}: Target creature you control gains haste until end of turn and can't be blocked this
//! turn.
// End of the generated card header.
// Provisional (unread 490fef6fa62d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarchesasSmuggler
    .abilities(&[
        Ability::DETHRONE,
        Ability::activated(Cost::mana(mana("{1}{U}{R}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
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
            ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::AndShared])])
    .card();
