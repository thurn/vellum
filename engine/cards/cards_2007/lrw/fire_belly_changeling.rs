// Generated from the card store by `just card header`: notes go below the end marker.
//! Fire-Belly Changeling {1}{R}
//! Creature — Shapeshifter, 1/1
//!
//! Changeling (This card is every creature type.)
//! {R}: This creature gets +1/+0 until end of turn. Activate no more than twice each turn.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FireBellyChangeling
    .keywords(Keywords::CHANGELING)
    .abilities(&[Ability::activated(Cost::mana(mana("{R}")))
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))
        .activate_twice_each_turn()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CHANGELING: &str = Card::FireBellyChangeling;
    const MOUNTAIN: &str = Card::Mountain;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("it can be activated twice in a turn, and twice again in the next turn")
                .battlefield(
                    P0,
                    &[CHANGELING, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN],
                )
                .actions(&[
                    ME.activates(CHANGELING, 0),
                    ME.can_activate(CHANGELING, true),
                    Resolve,
                    ME.pt(CHANGELING, 2, 1),
                    ME.activates(CHANGELING, 0),
                    ME.can_activate(CHANGELING, false),
                    Resolve,
                    ME.pt(CHANGELING, 3, 1),
                    ME.can_activate(CHANGELING, false),
                    ME.passes(),
                    ME.done_attacking(),
                    advance_to(2, TurnStep::PrecombatMain),
                    ME.pt(CHANGELING, 1, 1),
                    THEM.passes(),
                    ME.can_activate(CHANGELING, true),
                ]),
        ];
}
