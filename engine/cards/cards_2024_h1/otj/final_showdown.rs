// Generated from the card store by `just card header`: notes go below the end marker.
//! Final Showdown {W}
//! Instant
//!
//! Spree (Choose one or more additional costs.)
//! + {1} — All creatures lose all abilities until end of turn.
//! + {1} — Choose a creature you control. It gains indestructible until end of turn.
//! + {3}{W}{W} — Destroy all creatures.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FinalShowdown
    .abilities(&[Ability::modal(&Modal::spree(&[
        Mode::new(
            &modify(
                permanents(creature()),
                &[Modification::LoseAllAbilities],
                Duration::EndOfTurn,
            ),
            &[],
        )
        .costed(mana("{1}"), None),
        Mode::new(
            &sequence(&[
                choose(
                    you(),
                    permanents(Filter::All(&[creature(), yours()])),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                modify(
                    those(),
                    &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                    Duration::EndOfTurn,
                ),
            ]),
            &[],
        )
        .costed(mana("{1}"), None),
        Mode::new(&destroy(permanents(creature())), &[]).costed(mana("{3}{W}{W}"), None),
    ]))])
    .card();
