// Generated from the card store by `just card header`: notes go below the end marker.
//! Incinerate {1}{R}
//! Instant
//!
//! Incinerate deals 3 damage to any target. A creature dealt damage this way can't be regenerated
//! this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Incinerate
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(3),
            // The kernel bans regeneration only for the plain set of what was damaged, so
            // "a creature" is asked of the target.
            if_then(
                exists(&Objects::Matching(&target(), creature())),
                &change_rule(
                    &RuleChange {
                        players: Players::You,
                        what: Governed::Regenerate(those()),
                        when: When::Never,
                    },
                    Duration::EndOfTurn,
                ),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const INCINERATE: &str = Card::Incinerate;
    const POLUKRANOS: &str = Card::PolukranosWorldEater;

    pub const SCENARIOS: &[Scenario] = &[
        // Polukranos survives the 3 damage. A shield made afterwards does not save it.
        Scenario::new("Incinerate stops a damaged creature from regenerating this turn")
            .interaction(&[Card::PolukranosWorldEater, Card::HerosDownfall])
            .hand(P0, &[INCINERATE, Card::HerosDownfall, Prop::Regeneration])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Plains,
                ],
            )
            .battlefield(P1, &[POLUKRANOS])
            .actions(&[
                ME.casts(INCINERATE),
                ME.targets(POLUKRANOS),
                Resolve,
                ME.casts(Prop::Regeneration),
                Resolve,
                ME.casts(Card::HerosDownfall),
                Resolve,
                THEM.has(Zone::Graveyard, POLUKRANOS, 1),
            ]),
    ];
}
