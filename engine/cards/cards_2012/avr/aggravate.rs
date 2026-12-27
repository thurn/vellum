// Generated from the card store by `just card header`: notes go below the end marker.
//! Aggravate {3}{R}{R}
//! Instant
//!
//! Aggravate deals 1 damage to each creature target player controls. Each creature dealt damage
//! this way attacks this turn if able.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Aggravate
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(permanents_controlled_by(
                    &const { target_player() },
                    creature(),
                )),
                amount: Amount::Fixed(1),
            },
            change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::MustAttack(those()),
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const AGGRAVATE: &str = Card::Aggravate;

    pub const SCENARIOS: &[Scenario] = &[
        // The shield counter prevents the damage, so that creature was dealt none.
        Scenario::new("only the creatures that were dealt damage must attack")
            .battlefield(P0, &[Card::Mountain; 5])
            .hand(P0, &[AGGRAVATE])
            .battlefield(P1, &[Prop::GreenCreature])
            .permanents(
                P1,
                &[Permanent::new(Prop::Shielded).counters(CounterKind::Shield, 1)],
            )
            .at(2, P1, TurnStep::Upkeep)
            .actions(&[
                ME.casts(AGGRAVATE),
                ME.targets_player(THEM),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                // Either creature, and no way to declare no attackers.
                THEM.deciding(DecisionKind::Attacker, 2),
                THEM.attacks_with(Prop::GreenCreature),
                THEM.done_attacking(),
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(18),
                THEM.tapped(Prop::Shielded, 0),
            ]),
    ];
}
