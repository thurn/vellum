// Generated from the card store by `just card header`: notes go below the end marker.
//! Titania, Rugged Rumbler {2}{B/G}
//! Legendary Creature — Human Villain, 5/5
//!
//! As an additional cost to cast this spell, discard a card or pay {2}.
//! Ward—Discard a card or pay {2}. (Whenever this creature becomes the target of a spell or ability
//! an opponent controls, counter it unless that player discards a card or pays {2}.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Discard a card or pay {2}."
const WAYS: CostPart = CostPart::OneOf(&[
    Cost::part(&const { CostPart::discard(Filter::Any) }),
    Cost::mana(mana("{2}")),
]);

pub static CARD: CardDef = Printed::TitaniaRuggedRumbler
    .additional_cost(&[WAYS])
    .abilities(&[Ability::ward(Cost::part(&WAYS))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TITANIA: &str = Card::TitaniaRuggedRumbler;
    const BOLT: &str = Card::LightningBolt;

    pub const SCENARIOS: &[Scenario] = &[
        // The opponent pays {2} rather than discard, and Titania survives the Bolt.
        Scenario::new("Titania's ward is paid with two mana")
            .interaction(&[BOLT])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[TITANIA])
            .battlefield(P1, &[Card::Mountain, Card::Mountain, Card::Mountain])
            .hand(P1, &[BOLT])
            .actions(&[
                THEM.casts(BOLT),
                THEM.targets(TITANIA),
                Resolve,
                THEM.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                Resolve,
                THEM.tapped(Card::Mountain, 3),
                ME.controls(TITANIA, 1),
            ]),
        // With one Mountain the opponent can only discard, and may decline.
        Scenario::new("Titania's ward counters a spell whose controller discards nothing")
            .interaction(&[BOLT])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[TITANIA])
            .battlefield(P1, &[Card::Mountain])
            .hand(P1, &[BOLT, Card::GrizzlyBears])
            .actions(&[
                THEM.casts(BOLT),
                THEM.targets(TITANIA),
                Resolve,
                THEM.answers(DecisionKind::Mode, Pick::Done),
                THEM.has(Zone::Graveyard, BOLT, 1),
                THEM.has(Zone::Hand, Card::GrizzlyBears, 1),
                ME.controls(TITANIA, 1),
            ]),
    ];
}
