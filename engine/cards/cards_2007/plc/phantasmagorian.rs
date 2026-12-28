// Generated from the card store by `just card header`: notes go below the end marker.
//! Phantasmagorian {5}{B}{B}
//! Creature — Horror, 6/6
//!
//! When you cast this spell, any player may discard three cards. If a player does, counter
//! Phantasmagorian.
//! Discard three cards: Return this card from your graveyard to your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THREE_CARDS: CostPart = CostPart::Chosen(
    CostAction::Discard,
    Chosen {
        zone: Zone::Hand,
        filter: Filter::Any,
        other: false,
        measure: Measure::Count(3),
    },
);

pub static CARD: CardDef = Printed::Phantasmagorian
    .abilities(&[
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .effect(&for_each_player(
                each_player(),
                &sequence(&[
                    may_pay_cost(that_player(), Cost::part(&THREE_CARDS)),
                    if_then(Condition::Did, &counter(this())),
                ]),
            )),
        Ability::activated(Cost::part(&THREE_CARDS))
            .in_graveyard()
            .effect(&return_to_hand(this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PHANTASM: &str = "Phantasmagorian";

    pub const SCENARIOS: &[Scenario] = &[
        // A player with two cards can't discard three and is not asked. Discarding three cards
        // later returns it from the graveyard.
        Scenario::new("Phantasmagorian: the third player discards, and it comes back")
            .seats(3)
            .battlefield(P0, &[Card::Swamp; 7])
            .hand(P0, &[PHANTASM, Card::Plains, Card::Plains, Card::Plains])
            .hand(P1, &[Card::Island; 2])
            .hand(P2, &[Card::Forest; 3])
            .actions(&[
                ME.casts(PHANTASM),
                Resolve,
                ME.no(),
                Player(P2).yes(),
                Player(P2).has_cards(Zone::Hand, 0),
                ME.has_cards(Zone::Graveyard, 1),
                ME.activates(PHANTASM, 1),
                Resolve,
                ME.has_cards(Zone::Graveyard, 3),
                ME.has_cards(Zone::Hand, 1),
            ]),
    ];
}
