// Generated from the card store by `just card header`: notes go below the end marker.
//! Shellshock {X}{R}
//! Instant
//!
//! For each opponent, choose up to one target creature that player controls. Shellshock deals X
//! damage to each of those creatures. You create a Mutagen token for each creature dealt damage
//! this way. (They're artifacts with "{1}, {T}, Sacrifice this token: Put a +1/+1 counter on target
//! creature. Activate only as a sorcery.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::MUTAGEN;

/// "For each creature dealt damage this way": those the damage instruction dealt damage to, so a
/// creature whose damage was all prevented is not counted.
const DAMAGED: Objects = Objects::Matching(&Objects::Those, creature());

pub static CARD: CardDef = Printed::Shellshock
    .abilities(&[Ability::spell()
        .target(
            &TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                .for_each_opponent(),
        )
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::X,
            },
            create_tokens_arriving(you(), &MUTAGEN, Amount::Count(&DAMAGED), Arrival::NONE),
        ]))])
    .card()
    .creating(&[&MUTAGEN]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SHELLSHOCK: &str = Card::Shellshock;
    const MOUNTAIN: &str = Card::Mountain;
    const BEARS: &str = Card::GrizzlyBears;
    /// "Prevent all damage that would be dealt to Cho-Manno."
    const CHO_MANNO: &str = Card::ChoMannoRevolutionary;
    const THIRD: Player = Player(P2);

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("only the creatures actually damaged among three players count")
            .seats(3)
            .interaction(&[CHO_MANNO])
            .hand(P0, &[SHELLSHOCK])
            .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
            .battlefield(P1, &[BEARS])
            .battlefield(P2, &[CHO_MANNO])
            .actions(&[
                ME.casts(SHELLSHOCK),
                ME.x(2),
                ME.target_count(2),
                ME.targets(BEARS),
                Resolve,
                THEM.has(Zone::Graveyard, BEARS, 1),
                THIRD.controls(CHO_MANNO, 1),
                ME.controls("Mutagen Token", 1),
            ]),
        Scenario::new("with no target it creates no token")
            .hand(P0, &[SHELLSHOCK])
            .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
            .battlefield(P1, &[BEARS])
            .actions(&[
                ME.casts(SHELLSHOCK),
                ME.x(2),
                ME.target_count(0),
                Resolve,
                ME.has(Zone::Graveyard, SHELLSHOCK, 1),
                ME.controls("Mutagen Token", 0),
            ]),
        Scenario::new("each of two copies counts its own damage")
            .hand(P0, &[SHELLSHOCK, SHELLSHOCK])
            .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
            .battlefield(P1, &[BEARS, BEARS])
            .actions(&[
                ME.casts(SHELLSHOCK),
                ME.x(1),
                ME.target_count(1),
                Resolve,
                ME.casts(SHELLSHOCK),
                ME.x(1),
                ME.target_count(1),
                ME.targets(BEARS),
                Resolve,
                ME.controls("Mutagen Token", 2),
            ]),
    ];
}
