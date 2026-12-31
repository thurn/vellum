// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul Exchange {B}{B}
//! Sorcery
//!
//! As an additional cost to cast this spell, exile a creature you control.
//! Return target creature card from your graveyard to the battlefield. Put a +2/+2 counter on that
//! creature if the exiled creature was a Thrull.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SoulExchange
    .additional_cost(&[CostPart::exile(
        1,
        Zone::Battlefield,
        creature_you_control(),
    )])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::graveyard_card(Filter::All(&[
            creature(),
            yours(),
        ])))
        .effect(&sequence(&[
            return_to_battlefield(target()),
            if_then(
                Condition::Is(
                    Objects::Paid(CostAction::Exile),
                    Filter::Subtype(Subtype::Thrull),
                ),
                &add_counters(those(), CounterKind::PlusTwoPlusTwo, 1),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const EXCHANGE: &str = Card::SoulExchange;
    const THRULL: &str = Card::ArmorThrull;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Soul Exchange puts a counter on the creature when a Thrull was exiled")
            .hand(P0, &[EXCHANGE])
            .battlefield(P0, &[Card::Swamp, Card::Swamp, THRULL])
            .graveyard(P0, &[Prop::Vanilla])
            .interaction(&[THRULL])
            .actions(&[
                ME.casts(EXCHANGE),
                Resolve,
                ME.has(Zone::Exile, THRULL, 1),
                ME.controls(Prop::Vanilla, 1),
                ME.counters(Prop::Vanilla, CounterKind::PlusTwoPlusTwo, 1),
                ME.pt(Prop::Vanilla, 4, 3),
            ]),
        Scenario::new("Soul Exchange adds no counter when the exiled creature was no Thrull")
            .hand(P0, &[EXCHANGE])
            .battlefield(P0, &[Card::Swamp, Card::Swamp, Prop::Flier])
            .graveyard(P0, &[Prop::Vanilla])
            .actions(&[
                ME.casts(EXCHANGE),
                Resolve,
                ME.has(Zone::Exile, Prop::Flier, 1),
                ME.controls(Prop::Vanilla, 1),
                ME.counters(Prop::Vanilla, CounterKind::PlusTwoPlusTwo, 0),
            ]),
    ];
}
