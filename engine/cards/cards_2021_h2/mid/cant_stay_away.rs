// Generated from the card store by `just card header`: notes go below the end marker.
//! Can't Stay Away {W}{B}
//! Sorcery
//!
//! Return target creature card with mana value 3 or less from your graveyard to the battlefield. It
//! gains "If this creature would die, exile it instead."
//! Flashback {3}{W}{B} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CantStayAway
    .abilities(&[Ability::spell()
        .target(&TargetSpec::graveyard_card(Filter::All(&[
            creature(),
            Filter::Whose(&Players::You),
            mana_value_at_most(3),
        ])))
        .effect(&sequence(&[
            return_to_battlefield(target()),
            Effect::ExiledInstead {
                objects: those(),
                of: Departure::DyingIndefinitely,
            },
        ]))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{3}{W}{B}"),
        parts: &[],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPELL: &str = Card::CantStayAway;
    const BEARS: &str = Prop::Vanilla;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("The returned creature still goes to exile if it dies next turn")
            .interaction(&[Card::LightningBolt])
            .battlefield(P0, &[Card::Plains, Card::Swamp])
            .graveyard(P0, &[BEARS])
            .hand(P0, &[SPELL])
            .battlefield(P1, &[Card::Mountain])
            .hand(P1, &[Card::LightningBolt])
            .library(P1, &[Card::Forest; 3])
            .actions(&[
                ME.casts(SPELL),
                Resolve,
                ME.controls(BEARS, 1),
                advance_to(2, TurnStep::Upkeep),
                THEM.casts(Card::LightningBolt),
                THEM.targets(BEARS),
                Resolve,
                ME.has(Zone::Exile, BEARS, 1),
            ]),
        Scenario::new("The creature gains the exile ability after an earlier removal")
            .interaction(&[Card::Humility, Card::LightningBolt])
            .battlefield(
                P0,
                &[Card::Plains, Card::Swamp, Card::Mountain, Card::Humility],
            )
            .graveyard(P0, &[BEARS])
            .hand(P0, &[SPELL, Card::LightningBolt])
            .actions(&[
                ME.casts(SPELL),
                Resolve,
                ME.casts(Card::LightningBolt),
                ME.targets(BEARS),
                Resolve,
                ME.has(Zone::Exile, BEARS, 1),
            ]),
        Scenario::new("Losing all abilities removes the replacement of dying")
            .interaction(&[Card::Humble, Card::LightningBolt])
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Swamp,
                    Card::Plains,
                    Card::Plains,
                    Card::Mountain,
                ],
            )
            .graveyard(P0, &[BEARS])
            .hand(P0, &[SPELL, Card::Humble, Card::LightningBolt])
            .actions(&[
                ME.casts(SPELL),
                Resolve,
                ME.casts(Card::Humble),
                Resolve,
                ME.casts(Card::LightningBolt),
                ME.targets(BEARS),
                Resolve,
                ME.has(Zone::Graveyard, BEARS, 1),
            ]),
        Scenario::new("Returning the creature to hand does not exile it")
            .interaction(&[Card::Unsummon])
            .battlefield(P0, &[Card::Plains, Card::Swamp, Card::Island])
            .graveyard(P0, &[BEARS])
            .hand(P0, &[SPELL, Card::Unsummon])
            .actions(&[
                ME.casts(SPELL),
                Resolve,
                ME.casts(Card::Unsummon),
                Resolve,
                ME.has(Zone::Hand, BEARS, 1),
            ]),
    ];
}
