// Generated from the card store by `just card header`: notes go below the end marker.
//! Alms {W}
//! Enchantment
//!
//! {1}, Exile the top card of your graveyard: Prevent the next 1 damage that would be dealt to
//! target creature this turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Alms
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[CostPart::exile_top_of_graveyard(Filter::Any)],
    ))
    .target(&TargetSpec::creature())
    .effect(&prevent_next_damage(Recipients::Permanents(target()), 1))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ALMS: &str = Card::Alms;

    pub const SCENARIOS: &[Scenario] = &[
        // Each activation takes the card that is then on top, and none is asked for.
        Scenario::new("Alms exiles the top card of the graveyard each time")
            .battlefield(P0, &[ALMS, Card::Plains, Card::Plains, Prop::Vanilla])
            .graveyard(P0, &[Card::Island, Card::Swamp, Card::Forest])
            .actions(&[
                ME.activates(ALMS, 0),
                ME.has(Zone::Exile, Card::Island, 1),
                ME.has(Zone::Graveyard, Card::Swamp, 1),
                ME.activates(ALMS, 0),
                ME.has(Zone::Exile, Card::Swamp, 1),
                ME.has(Zone::Graveyard, Card::Forest, 1),
            ]),
        Scenario::new("Alms can't be activated with an empty graveyard")
            .battlefield(P0, &[ALMS, Card::Plains, Prop::Vanilla])
            .hand(P0, &[Card::Island])
            .graveyard(P1, &[Card::Island])
            .actions(&[ME.can_activate(ALMS, false)]),
    ];
}
