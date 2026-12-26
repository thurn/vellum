// Generated from the card store by `just card header`: notes go below the end marker.
//! Glimmer Bairn {G}
//! Creature — Ouphe, 1/2
//!
//! Sacrifice a token: This creature gets +2/+2 until end of turn.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::GlimmerBairn
        .abilities(&[
            Ability::activated(Cost::of_parts(&[CostPart::sacrifice(Filter::Token)])).effect(
                &modify(this(), &[Modification::ModifyPt(2, 2)], Duration::EndOfTurn),
            ),
        ])
        .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BAIRN: &str = Card::GlimmerBairn;
    const TREASURE: Permanent = Permanent::token("Treasure Token");

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Glimmer Bairn sacrifices a token for +2/+2 and attacks as a 3/4")
                // Strike It Rich is what makes the Treasure.
                .interaction(&[Card::StrikeItRich])
                .battlefield(P0, &[BAIRN])
                .graveyard(P0, &[Card::StrikeItRich])
                .permanents(P0, &[TREASURE])
                .actions(&[
                    ME.activates(BAIRN, 0),
                    ME.controls("Treasure Token", 0),
                    Resolve,
                    ME.passes(),
                    ME.attacks_with(BAIRN),
                    advance_to(1, TurnStep::EndOfCombat),
                    THEM.life(17),
                ]),
        ];
}
