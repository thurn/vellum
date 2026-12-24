// Generated from the card store by `just card header`: notes go below the end marker.
//! Enter the Unknown {G}
//! Sorcery
//!
//! Target creature you control explores. (Reveal the top card of your library. Put that card into
//! your hand if it's a land. Otherwise, put a +1/+1 counter on the creature, then put the card back
//! or put it into your graveyard.)
//! You may play an additional land this turn.
// End of the generated card header.
// Provisional (unread b2f205791582, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EnterTheUnknown
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            explore(target()),
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::ExtraLandPlays(1),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
