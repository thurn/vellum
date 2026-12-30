// Generated from the card store by `just card header`: notes go below the end marker.
//! Desperate Gambit {R}
//! Instant
//!
//! Choose a source you control and flip a coin. If you win the flip, the next time that source
//! would deal damage this turn, it deals double that damage instead. If you lose the flip, the next
//! time it would deal damage this turn, prevent that damage.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DesperateGambit
    .abilities(&[Ability::spell().effect(&sequence(&[
        choose_damage_source(&Filter::Whose(&Players::You)),
        flip_coin(you()),
        if_else(
            if_you_win_the_flip(),
            &multiply_next_damage_by_that_source(2),
            &prevent_next_damage_by_that_source(),
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GAMBIT: &str = Card::DesperateGambit;
    const GIANT: &str = Card::HillGiant;
    const BOLT: &str = Card::LightningBolt;
    const PYROMANCER: &str = Card::ProdigalPyromancer;

    /// With this seed the coin is won.
    const WON: u64 = 1;
    /// With this seed it is lost.
    const LOST: u64 = 2;

    /// Hill Giant attacks alone. The sources are the Mountain, the Giant and the Gambit itself, and
    /// nothing of the other player's.
    const fn giant(name: &'static str) -> Scenario {
        Scenario::new(name)
            .battlefield(P0, &[Card::Mountain, GIANT])
            .battlefield(P1, &[Prop::Artifact])
            .hand(P0, &[GAMBIT])
    }

    /// Lightning Bolt waits on the stack as Desperate Gambit resolves, and is chosen.
    const fn bolt(name: &'static str) -> Scenario {
        Scenario::new(name)
            .interaction(&[BOLT])
            .battlefield(P0, &[Card::Mountain, Card::Mountain])
            .hand(P0, &[GAMBIT, BOLT])
    }

    pub const SCENARIOS: &[Scenario] = &[
        giant("Desperate Gambit doubles the damage of the chosen creature")
            .seed(WON)
            .actions(&[
                ME.casts(GAMBIT),
                Resolve,
                ME.deciding(DecisionKind::ChooseObject, 3),
                ME.picks(GIANT),
                ME.attacks_with(GIANT),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(14),
            ]),
        giant("Desperate Gambit prevents the damage of the chosen creature")
            .seed(LOST)
            .actions(&[
                ME.casts(GAMBIT),
                Resolve,
                ME.picks(GIANT),
                ME.attacks_with(GIANT),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(20),
            ]),
        bolt("Desperate Gambit doubles the damage of a spell on the stack")
            .seed(WON)
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(THEM),
                ME.casts(GAMBIT),
                Resolve,
                ME.picks(BOLT),
                Resolve,
                THEM.life(14),
            ]),
        bolt("Desperate Gambit prevents the damage of a spell on the stack")
            .seed(LOST)
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(THEM),
                ME.casts(GAMBIT),
                Resolve,
                ME.picks(BOLT),
                Resolve,
                THEM.life(20),
            ]),
        // The ruling: the source may be what an ability on the stack refers to, though it has left.
        Scenario::new("Desperate Gambit is about a creature that has left the battlefield")
            .interaction(&[PYROMANCER, BOLT])
            .seed(WON)
            .battlefield(P0, &[Card::Mountain, Card::Mountain, PYROMANCER])
            .hand(P0, &[GAMBIT, BOLT])
            .actions(&[
                ME.activates(PYROMANCER, 0),
                ME.targets_player(THEM),
                ME.casts(BOLT),
                ME.targets(PYROMANCER),
                Resolve,
                ME.has(Zone::Graveyard, PYROMANCER, 1),
                ME.casts(GAMBIT),
                Resolve,
                ME.picks(PYROMANCER),
                Resolve,
                THEM.life(18),
            ]),
    ];
}
