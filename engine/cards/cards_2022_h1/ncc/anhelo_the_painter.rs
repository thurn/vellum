// Generated from the card store by `just card header`: notes go below the end marker.
//! Anhelo, the Painter {U}{B}{R}
//! Legendary Creature — Vampire Assassin, 1/3
//!
//! Deathtouch
//! The first instant or sorcery spell you cast each turn has casualty 2. (As you cast that spell,
//! you may sacrifice a creature with power 2 or greater. When you do, copy the spell and you may
//! choose new targets for the copy.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AnheloThePainter
    .keywords(Keywords::DEATHTOUCH)
    .abilities(
        &[Ability::rule_change(&RuleChange::first_spell_has_casualty(
            instant_or_sorcery(),
            2,
        ))],
    )
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ANHELO: &str = Card::AnheloThePainter;
    const BOLT: &str = Card::LightningBolt;
    const BEARS: &str = Prop::GreenCreature;

    /// `P0` casts a Bolt and pays its casualty cost.
    const PAYS_CASUALTY: Action = Action::Cast {
        player: P0,
        card: BOLT,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("the first instant of a turn is copied for a sacrificed creature")
            .interaction(&[BOLT])
            .battlefield(P0, &[ANHELO, BEARS, Card::Mountain, Card::Mountain])
            .hand(P0, &[BOLT, BOLT])
            .actions(&[
                PAYS_CASUALTY,
                ME.targets_player(THEM),
                ME.has(Zone::Graveyard, BEARS, 1),
                Resolve,
                ME.targets_player(THEM),
                Resolve,
                Resolve,
                THEM.life(14),
                // The second instant of the turn has no casualty.
                ME.casts(BOLT),
                ME.targets_player(THEM),
                stack(1),
                Resolve,
                THEM.life(11),
            ]),
        Scenario::new("the first instant of another player's turn has casualty")
            .interaction(&[BOLT])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[ANHELO, BEARS, Card::Mountain])
            .hand(P0, &[BOLT])
            .actions(&[
                PAYS_CASUALTY,
                ME.targets_player(THEM),
                Resolve,
                ME.targets_player(THEM),
                Resolve,
                Resolve,
                THEM.life(14),
            ]),
    ];
}
