// Generated from the card store by `just card header`: notes go below the end marker.
//! Brazen Dwarf {1}{R}
//! Creature — Dwarf Shaman, 1/3
//!
//! Whenever you roll one or more dice, this creature deals 1 damage to each opponent.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrazenDwarf
    .abilities(&[Ability::triggered(&Trigger::rolled_dice(Players::You))
        .effect(&deal_damage_to(each_opponent(), 1))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ROLLER: &str = Card::ArcaneInvestigator;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Brazen Dwarf deals 1 damage to each opponent for its controller's roll")
            .interaction(&[ROLLER])
            .rolls(&[4])
            .battlefield(P0, &[Card::BrazenDwarf, ROLLER])
            .permanents(P0, &[Permanent::new(Card::Island); 6])
            .actions(&[
                ME.activates(ROLLER, 0),
                Resolve,
                stack(1),
                Resolve,
                THEM.life(19),
                ME.life(20),
            ]),
        Scenario::new("Brazen Dwarf ignores a die its opponent rolls")
            .interaction(&[ROLLER])
            .rolls(&[4])
            .battlefield(P0, &[ROLLER])
            .battlefield(P1, &[Card::BrazenDwarf])
            .permanents(P0, &[Permanent::new(Card::Island); 6])
            .actions(&[ME.activates(ROLLER, 0), Resolve, stack(0), ME.life(20)]),
    ];
}
