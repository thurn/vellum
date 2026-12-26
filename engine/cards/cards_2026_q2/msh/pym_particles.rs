// Generated from the card store by `just card header`: notes go below the end marker.
//! Pym Particles {U}
//! Sorcery
//!
//! Target creature gains vigilance until end of turn and can't be blocked this turn.
//! Draw a card.
// End of the generated card header.
// Provisional (unread 6a6451bb3272, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PymParticles
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            sequence(&[
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::VIGILANCE)],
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
            ]),
            draw(you(), 1),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::AndShared, Join::Stop])])
    .card();
