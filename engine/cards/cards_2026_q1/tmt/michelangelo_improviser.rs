// Generated from the card store by `just card header`: notes go below the end marker.
//! Michelangelo, Improviser {3}{G}
//! Legendary Creature — Mutant Ninja Turtle, 4/4
//!
//! Sneak {2}{G}{G} (You may cast this spell for {2}{G}{G} if you also return an unblocked attacker
//! you control to hand during the declare blockers step. He enters tapped and attacking.)
//! Whenever Michelangelo deals combat damage to a player, you may put a creature card and/or a land
//! card from your hand onto the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MichelangeloImproviser
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            choose_one_of_each(
                you(),
                Objects::Matching(
                    &cards_in(Zone::Hand, &Players::You, Filter::Any),
                    Filter::AnyOf(&[Filter::Types(Types::CREATURE), Filter::Types(Types::LAND)]),
                ),
                Prompt::new(Purpose::Choose).places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&onto_battlefield_under(those(), you())),
        ])),
    ])
    .casting(&[CastingOption::keyed(CostKeyword::Sneak, mana("{2}{G}{G}"))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MICHELANGELO: &str = Card::MichelangeloImproviser;
    const ARBOR: &str = Card::DryadArbor;
    const BEARS: &str = Card::GrizzlyBears;
    const FOREST: &str = Card::Forest;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("a land creature takes one of the two places")
            .battlefield(P0, &[MICHELANGELO])
            .hand(P0, &[ARBOR, BEARS])
            .actions(&[
                ME.passes(),
                ME.attacks_with(MICHELANGELO),
                advance_to(1, TurnStep::CombatDamage),
                Resolve,
                ME.picks_up_to(ARBOR),
                ME.picks_up_to(BEARS),
                ME.controls(ARBOR, 1),
                ME.controls(BEARS, 1),
            ]),
        Scenario::new("no card need be put onto the battlefield")
            .battlefield(P0, &[MICHELANGELO])
            .hand(P0, &[FOREST, BEARS])
            .actions(&[
                ME.passes(),
                ME.attacks_with(MICHELANGELO),
                advance_to(1, TurnStep::CombatDamage),
                Resolve,
                ME.done_picking(),
                ME.controls(FOREST, 0),
                ME.controls(BEARS, 0),
            ]),
    ];
}
