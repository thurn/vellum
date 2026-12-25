// Generated from the card store by `just card header`: notes go below the end marker.
//! Taigam's Strike {3}{U}
//! Sorcery
//!
//! Target creature gets +2/+0 until end of turn and can't be blocked this turn.
//! Rebound (If you cast this spell from your hand, exile it as it resolves. At the beginning of
//! your next upkeep, you may cast this card from exile without paying its mana cost.)
// End of the generated card header.
// Provisional (unread f3ab8c41f68b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TaigamsStrike
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::ModifyPt(2, 0)],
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
        Ability::rebound(),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::AndShared])])
    .card();
