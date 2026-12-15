// Generated from the card store by `just card header`: notes go below the end marker.
//! Channeled Dragonfire {R}
//! Sorcery
//!
//! Channeled Dragonfire deals 2 damage to any target.
//! Harmonize {5}{R}{R} (You may cast this card from your graveyard for its harmonize cost. You may
//! tap a creature you control to reduce that cost by {X}, where X is its power. Then exile this
//! spell.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChanneledDragonfire
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(2))])
    .casting(&[CastingOption::harmonize(mana("{5}{R}{R}"))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DRAGONFIRE: &str = Card::ChanneledDragonfire;
    /// A white 3/1 flier: power 3 reduces the harmonize cost by {3}.
    const THREE: &str = Prop::Flier;
    /// A blue 2/1: power 2 reduces the cost to {3}{R}{R}, so both creatures are legal choices.
    const TWO: &str = Prop::Vanilla;
    const HARMONIZE: Action = Action::Cast {
        player: P0,
        card: DRAGONFIRE,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };

    pub const SCENARIOS: &[Scenario] = &[
        // Tapping a 3-power creature reduces {5}{R}{R} to {2}{R}{R} (4 of 5 Mountains tapped).
        Scenario::new("from the graveyard tapping a 3-power creature, pays {2}{R}{R} and deals 2, then exiled")
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    THREE,
                    TWO,
                ],
            )
            .graveyard(P0, &[DRAGONFIRE])
            .actions(&[
                HARMONIZE,
                ME.targets_player(THEM),
                ME.picks_up_to(THREE),
                Resolve,
                THEM.life(18),
                ME.tapped(THREE, 1),
                ME.tapped(Card::Mountain, 4),
                ME.has(Zone::Exile, DRAGONFIRE, 1),
                ME.has(Zone::Graveyard, DRAGONFIRE, 0),
            ]),
        // Tapping a 7-power creature reduces only generic mana, leaving {R}{R} to pay.
        Scenario::new("tapping a 7-power creature pays {R}{R}, colored mana is not reduced")
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::ScaledWurm,
                    THREE,
                ],
            )
            .graveyard(P0, &[DRAGONFIRE])
            .actions(&[
                HARMONIZE,
                ME.targets_player(THEM),
                ME.picks_up_to(Card::ScaledWurm),
                Resolve,
                THEM.life(18),
                ME.tapped(Card::ScaledWurm, 1),
                ME.tapped(Card::Mountain, 2),
                ME.has(Zone::Exile, DRAGONFIRE, 1),
            ]),
        // A card put directly into the graveyard without ever being cast can still be harmonized.
        Scenario::new("cast from the graveyard though never cast before")
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .graveyard(P0, &[DRAGONFIRE])
            .actions(&[
                HARMONIZE,
                ME.targets_player(THEM),
                Resolve,
                THEM.life(18),
                ME.tapped(Card::Mountain, 7),
                ME.has(Zone::Exile, DRAGONFIRE, 1),
            ]),
        // Harmonize does not change sorcery timing, so only Pass and Prop::Instant are offered.
        Scenario::new("not at instant speed, cannot be cast on the opponent's turn")
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Island,
                    Card::Island,
                    THREE,
                ],
            )
            .hand(P0, &[Prop::Instant])
            .graveyard(P0, &[DRAGONFIRE])
            .battlefield(P1, &[Card::Island, Card::Island])
            .hand(P1, &[Prop::Vanilla])
            .actions(&[
                THEM.casts(Prop::Vanilla),
                ME.deciding(DecisionKind::Priority, 2),
                ME.has(Zone::Graveyard, DRAGONFIRE, 1),
            ]),
    ];
}
