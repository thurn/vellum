// Generated from the card store by `just card header`: notes go below the end marker.
//! Dash Hopes {B}{B}
//! Instant
//!
//! When you cast this spell, any player may pay 5 life. If a player does, counter Dash Hopes.
//! Counter target spell.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DashHopes
    .abilities(&[
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .effect(&for_each_player(
                each_player(),
                &sequence(&[
                    may_pay_cost(that_player(), Cost::part(&CostPart::Life(5))),
                    if_then(Condition::Did, &counter(this())),
                ]),
            )),
        Ability::spell()
            .target(&TargetSpec::spell())
            .effect(&counter(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HOPES: &str = "Dash Hopes";

    pub const SCENARIOS: &[Scenario] = &[
        // Every player is asked in turn order from the active player, also after one has paid.
        // The second to pay still pays, and the spell Dash Hopes targeted resolves.
        Scenario::new("Dash Hopes: three players are each offered, and two pay")
            .seats(3)
            .battlefield(P0, &[Card::Plains])
            .hand(P0, &[Prop::Sorcery])
            .battlefield(P1, &[Card::Swamp, Card::Swamp, Prop::Vanilla])
            .hand(P1, &[HOPES])
            .actions(&[
                ME.casts(Prop::Sorcery),
                THEM.casts(HOPES),
                Resolve,
                ME.yes(),
                THEM.no(),
                Player(P2).yes(),
                ME.life(15),
                Player(P2).life(15),
                THEM.has_cards(Zone::Graveyard, 1),
                Resolve,
                THEM.life(23),
            ]),
    ];
}
