// Generated from the card store by `just card header`: notes go below the end marker.
//! Consume Spirit {X}{1}{B}
//! Sorcery
//!
//! Spend only black mana on X.
//! Consume Spirit deals X damage to any target and you gain X life.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::ConsumeSpirit
    .additional_cost(&[CostPart::SpendOnlyOnX(ManaColor::Black)])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::X,
            },
            Effect::GainLife {
                player: you(),
                amount: Amount::X,
            },
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPIRIT: &str = Card::ConsumeSpirit;
    const ELECTROMANCER: &str = Card::GoblinElectromancer;
    const SPHERE: &str = Card::SphereOfResistance;
    const CAETUS: &str = Card::InvasionOfSegovia;
    const CORPSE: &str = Card::WalkingCorpse;
    const BEARS: &str = Card::GrizzlyBears;
    const KRRIK: &str = Card::KrrikSonOfYawgmoth;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("only the Swamps left after {B} pay for X, and an Island pays for {1}")
            .hand(P0, &[SPIRIT])
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Island,
                    Card::Island,
                ],
            )
            .actions(&[
                ME.casts(SPIRIT),
                ME.deciding(DecisionKind::X, 3),
                ME.x(2),
                ME.targets_player(THEM),
                ME.tapped(Card::Swamp, 3),
                ME.tapped(Card::Island, 1),
                Resolve,
                ME.life(22),
                THEM.life(18),
            ]),
        // The reduction comes off {1}, so X still needs black mana for all of it. Any mana pays for the
        // increase.
        Scenario::new("a cost reduction and a cost increase leave X to be paid with black mana")
            .interaction(&[ELECTROMANCER, SPHERE])
            .hand(P0, &[SPIRIT])
            .battlefield(
                P0,
                &[
                    ELECTROMANCER,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Island,
                    Card::Island,
                ],
            )
            .battlefield(P1, &[SPHERE])
            .actions(&[
                ME.casts(SPIRIT),
                ME.deciding(DecisionKind::X, 2),
                ME.x(1),
                ME.targets_player(THEM),
                ME.tapped(Card::Swamp, 2),
                ME.tapped(Card::Island, 1),
                Resolve,
                ME.life(21),
                THEM.life(19),
            ]),
        // K'rrik's ability is about {B}, and {X} is still generic mana.
        Scenario::new("life pays for {B} under K'rrik but not for X")
            .interaction(&[KRRIK])
            .hand(P0, &[SPIRIT])
            .battlefield(P0, &[KRRIK, Card::Swamp, Card::Island])
            .actions(&[
                ME.casts(SPIRIT),
                ME.deciding(DecisionKind::X, 2),
                ME.x(1),
                ME.targets_player(THEM),
                ME.life(18),
                ME.tapped(Card::Swamp, 1),
                ME.tapped(Card::Island, 1),
                Resolve,
                Resolve,
                ME.life(19),
                THEM.life(19),
            ]),
        Scenario::new("convoke's black creatures pay for symbols of X and for {B}")
            .interaction(&[CAETUS, CORPSE])
            .hand(P0, &[SPIRIT])
            .battlefield(P0, &[CORPSE, CORPSE, Card::Swamp])
            .permanents(P0, &[Permanent::new(CAETUS).transformed()])
            .actions(&[
                ME.casts(SPIRIT),
                ME.deciding(DecisionKind::X, 3),
                ME.x(2),
                ME.targets_player(THEM),
                ME.chooses(DecisionKind::ManaPayment, CORPSE),
                ME.chooses(DecisionKind::ManaPayment, CORPSE),
                ME.tapped(CORPSE, 2),
                ME.tapped(Card::Swamp, 1),
                Resolve,
                ME.life(22),
                THEM.life(18),
            ]),
        // {X} is generic mana (CR 107.4b), so convoke lets a creature of any color tap for X,
        // while mana spent on any unpaid part of X must still be black.
        Scenario::new("convoke taps a non-black creature for X, and blue mana cannot pay the rest")
            .interaction(&[CAETUS])
            .hand(P0, &[SPIRIT])
            .battlefield(P0, &[BEARS, Card::Swamp, Card::Island, Card::Island])
            .permanents(P0, &[Permanent::new(CAETUS).transformed()])
            .actions(&[
                ME.casts(SPIRIT),
                ME.deciding(DecisionKind::X, 3),
                ME.x(2),
                ME.targets_player(THEM),
                ME.chooses(DecisionKind::ManaPayment, BEARS),
                ME.tapped(BEARS, 1),
                ME.tapped(Card::Swamp, 1),
                ME.tapped(Card::Island, 1),
                Resolve,
                ME.life(22),
                THEM.life(18),
            ]),
        Scenario::new("eight black creatures pay for Consume Spirit with convoke")
            .interaction(&[CAETUS, CORPSE])
            .hand(P0, &[SPIRIT])
            .battlefield(
                P0,
                &[
                    CORPSE,
                    CORPSE,
                    CORPSE,
                    CORPSE,
                    CORPSE,
                    CORPSE,
                    CORPSE,
                    CORPSE,
                    Card::Swamp,
                    Card::Island,
                ],
            )
            .permanents(P0, &[Permanent::new(CAETUS).transformed().tapped()])
            .actions(&[
                ME.casts(SPIRIT),
                ME.deciding(DecisionKind::X, 9),
                ME.x(8),
                ME.targets_player(THEM),
                ME.tapped(CORPSE, 8),
                ME.tapped(Card::Swamp, 1),
                ME.tapped(Card::Island, 1),
                Resolve,
                ME.life(28),
                THEM.life(12),
            ]),
    ];
}
