// Generated from the card store by `just card header`: notes go below the end marker.
//! Xenk, Paladin Unbroken {2}{W}{W}
//! Legendary Creature — Human Knight, 2/4
//!
//! Double strike
//! Auras you control have exalted. (Whenever a creature you control attacks alone, it gets +1/+1
//! until end of turn for each instance of exalted among permanents you control.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::XenkPaladinUnbroken
    .keywords(Keywords::DOUBLE_STRIKE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Subtype(Subtype::Aura),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[Ability::exalted()])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const XENK: &str = Card::XenkPaladinUnbroken;
    const HOLY: &str = Card::HolyStrength;
    const UNHOLY: &str = Card::UnholyStrength;
    const DISENCHANT: &str = Card::Disenchant;

    pub const SCENARIOS: &[Scenario] = &[
        // Each of two Auras has one exalted, and the destroyed one takes its own away.
        Scenario::new("each Aura has its own exalted")
            .interaction(&[HOLY, UNHOLY, DISENCHANT])
            .battlefield(
                P0,
                &[XENK, Card::Plains, Card::Swamp, Card::Plains, Card::Plains],
            )
            .hand(P0, &[HOLY, UNHOLY, DISENCHANT])
            .actions(&[
                ME.casts(HOLY),
                Resolve,
                ME.casts(UNHOLY),
                Resolve,
                ME.pt(XENK, 5, 7),
                ME.casts(DISENCHANT),
                ME.targets(UNHOLY),
                Resolve,
                ME.pt(XENK, 3, 6),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(XENK),
                Resolve,
                ME.pt(XENK, 4, 7),
            ]),
    ];
}
