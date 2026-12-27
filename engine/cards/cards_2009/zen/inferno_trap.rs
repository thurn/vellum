// Generated from the card store by `just card header`: notes go below the end marker.
//! Inferno Trap {3}{R}
//! Instant — Trap
//!
//! If you've been dealt damage by two or more creatures this turn, you may pay {R} rather than pay
//! this spell's mana cost.
//! Inferno Trap deals 4 damage to target creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InfernoTrap
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Fixed(4),
        })])
    .casting(&[CastingOption::alternative_if(
        &Condition::Compare(
            Amount::Tally(
                Players::You,
                Tally::DistinctCreaturesDealtDamageTo,
                Span::ThisTurn,
            ),
            Comparison::AtLeast,
            Amount::Fixed(2),
        ),
        mana("{R}"),
        &[],
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TRAP: &str = Card::InfernoTrap;
    /// Casts the Trap for its alternative cost.
    const SPRING: Action = Action::Cast {
        player: P0,
        card: TRAP,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Two creatures that dealt combat damage make the Trap cost one red mana")
                .at(2, P1, TurnStep::PrecombatMain)
                .battlefield(P0, &[Card::Mountain])
                .battlefield(P1, &[Prop::GreenCreature, Prop::GreenWhiteCreature])
                .hand(P0, &[TRAP])
                .actions(&[
                    advance_to(2, TurnStep::BeginningOfCombat),
                    THEM.passes(),
                    THEM.attacks_with(Prop::GreenCreature),
                    THEM.attacks_with(Prop::GreenWhiteCreature),
                    advance_to(2, TurnStep::PostcombatMain),
                    ME.life(15),
                    THEM.passes(),
                    SPRING,
                    ME.targets(Prop::GreenWhiteCreature),
                    THEM.has(Zone::Graveyard, Prop::GreenWhiteCreature, 1),
                ]),
        ];
}
