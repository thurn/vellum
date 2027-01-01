// Generated from the card store by `just card header`: notes go below the end marker.
//! The Fall of Kroog {4}{R}{R}
//! Sorcery
//!
//! Choose target opponent. Destroy target land that player controls. The Fall of Kroog deals 3
//! damage to that player and 1 damage to each creature they control.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheFallOfKroog
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::opponent(),
            TargetSpec::permanent(Filter::Types(Types::LAND)).controlled_by_target(0),
        ])
        .effect(&sequence(&[
            destroy(nth_target(1)),
            Effect::Damage(DamageInstruction::DealDamageSplit {
                from: this(),
                parts: &[
                    (Recipients::Players(target_player()), Amount::Fixed(3)),
                    (
                        Recipients::Permanents(permanents_controlled_by(
                            &target_player(),
                            creature(),
                        )),
                        Amount::Fixed(1),
                    ),
                ],
            }),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // Only the chosen opponent's lands are legal (CR 601.2c): P2 is chosen, so P1's two
        // lands are not offered and P2's one is.
        Scenario::new("only the chosen opponent's land may be destroyed")
            .seats(3)
            .hand(P0, &[Card::TheFallOfKroog])
            .battlefield(P0, &[Card::Mountain; 6])
            .battlefield(P1, &[Card::Island, Card::Forest, Card::GrizzlyBears])
            .battlefield(P2, &[Card::Plains, Card::SavannahLions])
            .actions(&[
                ME.casts(Card::TheFallOfKroog),
                ME.targets_player(Player(P2)),
                Resolve,
                Player(P2).has(Zone::Graveyard, Card::Plains, 1),
                Player(P2).has(Zone::Graveyard, Card::SavannahLions, 1),
                Player(P2).life(17),
                Player(P1).life(20),
                Player(P1).has(Zone::Graveyard, Card::Island, 0),
                Player(P1).has(Zone::Graveyard, Card::Forest, 0),
            ]),
        // An opponent with no land is not offered (CR 601.2c), so P1, the only one left with a
        // land, is the only choice.
        Scenario::new("an opponent with no land cannot be chosen")
            .seats(3)
            .hand(P0, &[Card::TheFallOfKroog])
            .battlefield(P0, &[Card::Mountain; 6])
            .battlefield(P1, &[Card::Island])
            .battlefield(P2, &[Card::SavannahLions])
            .actions(&[
                ME.casts(Card::TheFallOfKroog),
                Resolve,
                Player(P1).has(Zone::Graveyard, Card::Island, 1),
                Player(P1).life(17),
                Player(P2).life(20),
                Player(P2).has(Zone::Graveyard, Card::SavannahLions, 0),
            ]),
        // A copy's new player brings their own land (CR 707.10c): P2's Plains cannot stay
        // once P1 is chosen, so the copy destroys P1's Island.
        Scenario::new("a copy given a new opponent takes that opponent's land")
            .seats(3)
            .interaction(&[Card::Twincast])
            .hand(P0, &[Card::TheFallOfKroog, Card::Twincast])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Island,
                    Card::Island,
                ],
            )
            .battlefield(P1, &[Card::Island])
            .battlefield(P2, &[Card::Plains])
            .actions(&[
                ME.casts(Card::TheFallOfKroog),
                ME.targets_player(Player(P2)),
                ME.casts(Card::Twincast),
                Resolve,
                ME.targets_player(Player(P1)),
                Resolve,
                Player(P1).has(Zone::Graveyard, Card::Island, 1),
                Player(P1).life(17),
                Resolve,
                Player(P2).has(Zone::Graveyard, Card::Plains, 1),
                Player(P2).life(17),
            ]),
        // A copy may keep a land that has changed controller, illegal as it now is
        // (CR 707.10c): it is not moved to P1's Forest, and P1 still takes the damage.
        Scenario::new("a copy keeps a land that changed controller")
            .interaction(&[Card::RayOfCommand, Card::Twincast])
            .hand(
                P0,
                &[Card::TheFallOfKroog, Card::RayOfCommand, Card::Twincast],
            )
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .battlefield(P1, &[Card::DryadArbor, Card::Forest])
            .actions(&[
                ME.casts(Card::TheFallOfKroog),
                ME.targets(Card::DryadArbor),
                ME.casts(Card::RayOfCommand),
                Resolve,
                ME.casts(Card::Twincast),
                Resolve,
                ME.targets(Card::DryadArbor),
                Resolve,
                Player(P1).life(17),
                Player(P1).has(Zone::Graveyard, Card::Forest, 0),
                Resolve,
                Player(P1).life(14),
                Player(P1).has(Zone::Graveyard, Card::Forest, 0),
            ]),
        // The same as new targets are chosen for the spell itself (CR 115.7d).
        Scenario::new("new targets keep a land that changed controller")
            .interaction(&[Card::RayOfCommand, Card::Redirect])
            .hand(
                P0,
                &[Card::TheFallOfKroog, Card::RayOfCommand, Card::Redirect],
            )
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .battlefield(P1, &[Card::DryadArbor, Card::Forest])
            .actions(&[
                ME.casts(Card::TheFallOfKroog),
                ME.targets(Card::DryadArbor),
                ME.casts(Card::RayOfCommand),
                Resolve,
                ME.casts(Card::Redirect),
                Resolve,
                ME.targets(Card::DryadArbor),
                Resolve,
                Player(P1).life(17),
                Player(P1).has(Zone::Graveyard, Card::Forest, 0),
            ]),
        // A land that is illegal already holds nobody back (CR 115.7d): P2's land is P0's
        // now, so the copy may move to P1, who has no land, and keep it.
        Scenario::new("a copy moves to an opponent with no land past an illegal one")
            .seats(3)
            .interaction(&[Card::RayOfCommand, Card::Twincast])
            .hand(
                P0,
                &[Card::TheFallOfKroog, Card::RayOfCommand, Card::Twincast],
            )
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .battlefield(P2, &[Card::DryadArbor])
            .actions(&[
                ME.casts(Card::TheFallOfKroog),
                ME.casts(Card::RayOfCommand),
                Resolve,
                ME.casts(Card::Twincast),
                Resolve,
                ME.targets_player(Player(P1)),
                Resolve,
                Player(P1).life(17),
                Player(P2).life(20),
            ]),
    ];
}
