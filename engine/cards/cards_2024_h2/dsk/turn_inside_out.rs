// Generated from the card store by `just card header`: notes go below the end marker.
//! Turn Inside Out {R}
//! Instant
//!
//! Target creature gets +3/+0 until end of turn. When it dies this turn, manifest dread. (Look at
//! the top two cards of your library. Put one onto the battlefield face down as a 2/2 creature and
//! the other into your graveyard. Turn it face up any time for its mana cost if it's a creature
//! card.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TurnInsideOut
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::ModifyPt(3, 0)],
                    Duration::EndOfTurn,
                ),
                delay_with(1, target()),
            ])),
        Ability::triggered(
            &Trigger::of(
                vellum_card::TriggerEvent::Dies,
                vellum_card::Subject::Carried(Filter::Types(Types::CREATURE)),
            )
            .until(Duration::EndOfTurn),
        )
        .effect(&manifest_dread(you())),
    ])
    .card();
