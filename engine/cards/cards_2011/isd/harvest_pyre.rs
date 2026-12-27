// Generated from the card store by `just card header`: notes go below the end marker.
//! Harvest Pyre {1}{R}
//! Instant
//!
//! As an additional cost to cast this spell, exile X cards from your graveyard.
//! Harvest Pyre deals X damage to target creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HarvestPyre
    .additional_cost(&[CostPart::exile_x_from_graveyard(Filter::Any)])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: x(),
        })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PYRE: &str = Card::HarvestPyre;
    const SNAPCASTER: &str = Card::SnapcasterMage;
    const BREACH: &str = Card::UnderworldBreach;

    const LANDS: [&str; 6] = [
        Card::Island,
        Card::Island,
        Card::Mountain,
        Card::Mountain,
        Card::Mountain,
        Card::Mountain,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        // The spell is on the stack as its cost is paid, so it is not one of the X cards.
        Scenario::new("Harvest Pyre cast with flashback exiles X other cards of the graveyard")
            .interaction(&[SNAPCASTER])
            .hand(P0, &[SNAPCASTER])
            .battlefield(P0, &LANDS)
            .graveyard(P0, &[PYRE, Card::Swamp, Card::Swamp])
            .battlefield(P1, &[Prop::GreenCreature])
            .actions(&[
                ME.casts(SNAPCASTER),
                Resolve,
                Resolve,
                ME.casts(PYRE),
                ME.x(2),
                ME.targets(Prop::GreenCreature),
                Resolve,
                THEM.has(Zone::Graveyard, Prop::GreenCreature, 1),
                ME.has(Zone::Exile, Card::Swamp, 2),
                ME.has(Zone::Exile, PYRE, 1),
                ME.has_cards(Zone::Graveyard, 0),
            ]),
        // Escape takes three other cards of its own, which leaves two of the five for X.
        Scenario::new("Harvest Pyre that escapes exiles three cards more than X")
            .interaction(&[BREACH])
            .battlefield(P0, &[BREACH, Card::Mountain, Card::Mountain])
            .graveyard(
                P0,
                &[
                    PYRE,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .battlefield(P1, &[Prop::GreenCreature])
            .actions(&[
                ME.escapes(PYRE),
                ME.deciding(DecisionKind::X, 3),
                ME.x(2),
                Resolve,
                THEM.has(Zone::Graveyard, Prop::GreenCreature, 1),
                ME.has(Zone::Exile, Card::Swamp, 5),
                ME.has_cards(Zone::Graveyard, 1),
            ]),
    ];
}
