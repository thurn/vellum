// Generated from the card store by `just card header`: notes go below the end marker.
//! Part the Waterveil {4}{U}{U}
//! Sorcery
//!
//! Take an extra turn after this one. Exile Part the Waterveil.
//! Awaken 6—{6}{U}{U}{U} (If you cast this spell for {6}{U}{U}{U}, also put six +1/+1 counters on
//! target land you control and it becomes a 0/0 Elemental creature with haste. It's still a land.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PartTheWaterveil
    .abilities(&[Ability::spell()
        .target(
            &TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ]))
            .if_paid(CastingKind::Awaken),
        )
        .effect(&sequence(&[
            extra_turn(you()),
            exile(this()),
            if_then(
                Condition::Paid(CastingKind::Awaken),
                &awaken_land(target(), 6),
            ),
        ]))])
    .casting(&[CastingOption::Awaken {
        cost: mana("{6}{U}{U}{U}"),
        counters: 6,
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPELL: &str = Card::PartTheWaterveil;

    /// P0 casts the spell for its awaken cost.
    const AWAKENS: Action = Action::Cast {
        player: P0,
        card: SPELL,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Part the Waterveil exiles itself and still awakens its land")
            .hand(P0, &[SPELL])
            .battlefield(P0, &[Card::Island; 10])
            .actions(&[
                AWAKENS,
                Resolve,
                ME.has(Zone::Exile, SPELL, 1),
                ME.pt(Card::Island, 6, 6),
            ]),
        // The ruling: a Part the Waterveil whose only target became illegal doesn't resolve,
        // so it isn't exiled and its controller takes no extra turn.
        Scenario::new("Part the Waterveil whose land has left goes to the graveyard")
            .interaction(&[Card::Boomerang])
            .hand(P0, &[SPELL])
            .battlefield(P0, &[Card::Island; 10])
            .permanents(P0, &[Permanent::new(Card::Forest)])
            .hand(P1, &[Card::Boomerang])
            .battlefield(P1, &[Card::Island; 2])
            .actions(&[
                AWAKENS,
                ME.targets(Card::Forest),
                THEM.casts(Card::Boomerang),
                THEM.targets(Card::Forest),
                stack(0),
                ME.has(Zone::Hand, Card::Forest, 1),
                ME.has(Zone::Graveyard, SPELL, 1),
            ]),
    ];
}
