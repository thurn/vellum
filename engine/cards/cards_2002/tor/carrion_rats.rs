// Generated from the card store by `just card header`: notes go below the end marker.
//! Carrion Rats {B}
//! Creature — Rat, 2/1
//!
//! Whenever this creature attacks or blocks, any player may exile a card from their graveyard. If a
//! player does, this creature assigns no combat damage this turn.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CarrionRats
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS.also(&Trigger::BLOCKS)).effect(&for_each_player(
            each_player(),
            &sequence(&[
                may_pay_cost(
                    that_player(),
                    Cost::part(&CostPart::exile(1, Zone::Graveyard, Filter::Any)),
                ),
                if_then(
                    Condition::Did,
                    &change_rule(
                        &assigns_combat_damage(Objects::This, Assigns::Nothing),
                        Duration::EndOfTurn,
                    ),
                ),
            ]),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // Any player may pay, not only the Rats' controller, and the Rats then deal nothing.
        Scenario::new("The defending player exiles a card, so Carrion Rats deal no damage")
            .battlefield(P0, &[Card::CarrionRats])
            .graveyard(P1, &[Prop::Vanilla])
            .actions(&[
                ME.attacks_with(Card::CarrionRats),
                Resolve,
                THEM.yes(),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(20),
                THEM.has(Zone::Exile, Prop::Vanilla, 1),
            ]),
    ];
}
