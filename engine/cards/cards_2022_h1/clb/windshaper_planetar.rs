// Generated from the card store by `just card header`: notes go below the end marker.
//! Windshaper Planetar {4}{W}
//! Creature — Angel, 4/4
//!
//! Flash
//! Flying
//! When this creature enters during the declare attackers step, for each attacking creature, you
//! may reselect which player or permanent that creature is attacking. (It can't attack its
//! controller or their permanents.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WindshaperPlanetar
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[when_enters(&Effect::Keyword(&KeywordEffect::Combat(
        CombatEffect::ReselectAttackTarget {
            attackers: permanents(Filter::All(&[creature(), Filter::Attacking])),
            optional: true,
        },
    )))
    .only_if(&Condition::During {
        turn: None,
        point: TurnPoint::Step(TurnStep::DeclareAttackers),
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PLANETAR: &str = Card::WindshaperPlanetar;
    const PLAINS: &str = Card::Plains;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("With no other defender the attacker keeps attacking the same player")
                .hand(P0, &[PLANETAR])
                .battlefield(P0, &[Prop::Vanilla, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS])
                .actions(&[
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.attacks_with(Prop::Vanilla),
                    ME.casts(PLANETAR),
                    Resolve,
                    Resolve,
                    advance_to(1, TurnStep::PostcombatMain),
                    THEM.life(18),
                ]),
        ];
}
