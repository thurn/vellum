// Generated from the card store by `just card header`: notes go below the end marker.
//! Tectonic Rift {3}{R}
//! Sorcery
//!
//! Destroy target land. Creatures without flying can't block this turn.
// End of the generated card header.
// Provisional (unread c29b90221c9b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TectonicRift
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&sequence(&[
            destroy(target()),
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Block(permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Not(&Filter::Keywords(Keywords::FLYING)),
                    ]))),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            ),
        ]))])
    .card();
