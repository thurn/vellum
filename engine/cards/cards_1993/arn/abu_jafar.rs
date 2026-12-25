// Generated from the card store by `just card header`: notes go below the end marker.
//! Abu Ja'far {W}
//! Creature — Human, 0/1
//!
//! When this creature dies, destroy all creatures blocking or blocked by it. They can't be
//! regenerated.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AbuJafar
    .abilities(&[
        Ability::triggered(&Trigger::DIES).effect(&destroy_without_regeneration(permanents(
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::InCombatWith(CombatSide::Either, &this()),
            ]),
        ))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ABU: &str = Card::AbuJafar;
    const BEARS: &str = Prop::GreenCreature;
    const LIGHTNING: &str = Card::LightningBolt;
    const REKNIT: &str = Card::Reknit;

    const fn blocks_the_bears(name: &'static str) -> Scenario {
        Scenario::new(name)
            .interaction(&[LIGHTNING, REKNIT])
            .battlefield(
                P0,
                &[
                    ABU,
                    Card::Forest,
                    Card::Forest,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .battlefield(P1, &[BEARS])
            .hand(P0, &[LIGHTNING, LIGHTNING, REKNIT])
            .at(2, P1, TurnStep::PrecombatMain)
    }

    pub const SCENARIOS: &[Scenario] = &[
        // The ability asks what Abu Ja'far blocked as it last existed on the battlefield
        // ([CR 608.2h]): "if it's no longer in that zone ... the effect uses the object's last
        // known information."
        //
        // [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
        blocks_the_bears("Abu Ja'far destroys what it blocked although it died before damage")
            .actions(&[
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                ME.passes(),
                THEM.attacks_with(BEARS),
                ME.passes(),
                ME.chooses(DecisionKind::Blocker, ABU),
                advance_to(2, TurnStep::DeclareBlockers),
                THEM.passes(),
                ME.casts(LIGHTNING),
                ME.targets(ABU),
                Resolve,
                Resolve,
                ME.has(Zone::Graveyard, ABU, 1),
                THEM.has(Zone::Graveyard, BEARS, 1),
            ]),
        // A creature that regenerated has been removed from combat ([CR 701.19a]), so nothing
        // blocks it as Abu Ja'far dies.
        //
        // [CR 701.19a]: https://yawgatog.com/resources/magic-rules/#R70119a
        blocks_the_bears("Abu Ja'far spares a creature that was removed from combat").actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            ME.passes(),
            THEM.attacks_with(BEARS),
            ME.passes(),
            ME.chooses(DecisionKind::Blocker, ABU),
            advance_to(2, TurnStep::DeclareBlockers),
            THEM.passes(),
            ME.casts(REKNIT),
            ME.targets(BEARS),
            Resolve,
            THEM.passes(),
            ME.casts(LIGHTNING),
            ME.targets(BEARS),
            Resolve,
            THEM.controls(BEARS, 1),
            advance_to(2, TurnStep::EndOfCombat),
            THEM.passes(),
            ME.casts(LIGHTNING),
            ME.targets(ABU),
            Resolve,
            ME.has(Zone::Graveyard, ABU, 1),
            THEM.controls(BEARS, 1),
        ]),
    ];
}
