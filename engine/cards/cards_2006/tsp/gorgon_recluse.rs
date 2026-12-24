// Generated from the card store by `just card header`: notes go below the end marker.
//! Gorgon Recluse {3}{B}{B}
//! Creature — Gorgon, 2/4
//!
//! Whenever this creature blocks or becomes blocked by a nonblack creature, destroy that creature
//! at end of combat.
//! Madness {B}{B} (If you discard this card, discard it into exile. When you do, cast it for its
//! madness cost or put it into your graveyard.)
// End of the generated card header.
// Provisional (unread 64f038bef35d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GorgonRecluse
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::blocks_or_becomes_blocked_by(
                    &const {
                        Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Not(&Filter::Colors(Colors::BLACK)),
                        ])
                    },
                )
            },
        )
        .effect(&delay_with(2, Objects::TriggeredOn)),
        Ability::madness(),
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::EachPlayer).next())
            .effect(&destroy(Objects::Carried)),
    ])
    .casting(&[CastingOption::Madness(mana("{B}{B}"))])
    .card();
