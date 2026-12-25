// Generated from the card store by `just card header`: notes go below the end marker.
//! Kuro, Pitlord {6}{B}{B}{B}
//! Legendary Creature — Demon Spirit, 9/9
//!
//! At the beginning of your upkeep, sacrifice Kuro unless you pay {B}{B}{B}{B}.
//! Pay 1 life: Target creature gets -1/-1 until end of turn.
// End of the generated card header.
// Provisional (unread 13886f40d592, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::KuroPitlord
        .abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(
                &unless_pays(&sacrifice(this()), you(), mana("{B}{B}{B}{B}")),
            ),
            Ability::activated(Cost::of_parts(&[CostPart::Life(1)]))
                .target(&TargetSpec::creature())
                .effect(&modify(
                    target(),
                    &[Modification::ModifyPt(-1, -1)],
                    Duration::EndOfTurn,
                )),
        ])
        .card();
