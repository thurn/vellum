// Generated from the card store by `just card header`: notes go below the end marker.
//! Enlarge {3}{G}{G}
//! Sorcery
//!
//! Target creature gets +7/+7 and gains trample until end of turn. It must be blocked this turn if
//! able. (A creature with trample can deal excess combat damage to the player or planeswalker it's
//! attacking.)
// End of the generated card header.
// Provisional (unread 44b13057c096, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Enlarge
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            modify(
                target(),
                &[
                    Modification::ModifyPt(7, 7),
                    Modification::AddKeywords(Keywords::TRAMPLE),
                ],
                Duration::EndOfTurn,
            ),
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::MustBeBlocked(target()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
