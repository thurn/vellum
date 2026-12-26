// Generated from the card store by `just card header`: notes go below the end marker.
//! Ashaya, Soul of the Wild {3}{G}{G}
//! Legendary Creature — Elemental, */*
//!
//! Ashaya's power and toughness are each equal to the number of lands you control.
//! Nontoken creatures you control are Forest lands in addition to their other types. (They're still
//! affected by summoning sickness.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static LANDS: Amount = Amount::Count(&permanents(Filter::All(&[
    Filter::Types(Types::LAND),
    Filter::Whose(&Players::You),
])));

pub static CARD: CardDef = Printed::AshayaSoulOfTheWild
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(&LANDS, &LANDS)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                creature(),
                Filter::Not(&Filter::Token),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[
                Modification::AddTypes(Types::LAND),
                Modification::AddSubtype(Subtype::Forest),
            ],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ASHAYA: &str = Card::AshayaSoulOfTheWild;

    pub const SCENARIOS: &[Scenario] = &[
        // The creatures P0 controls are Forest lands, so Ashaya counts itself, the other
        // creature, the Forest and Dryad Arbor, a land creature already. P1's creature is none.
        Scenario::new("Ashaya makes its controller's creatures Forests and counts them")
            .interaction(&[Card::DryadArbor])
            .battlefield(P0, &[ASHAYA, Prop::Flier, Card::Forest, Card::DryadArbor])
            .battlefield(P1, &[Prop::Vanilla])
            .hand(P0, &[Card::Forest])
            .actions(&[
                ME.pt(ASHAYA, 4, 4),
                ME.has_subtype(Prop::Flier, Subtype::Forest, true),
                ME.has_subtype(Card::DryadArbor, Subtype::Forest, true),
                THEM.has_subtype(Prop::Vanilla, Subtype::Forest, false),
            ]),
        // Tokens are not affected: Raise the Alarm's two Soldiers leave Ashaya's count at the
        // Plains and Ashaya itself. The Plains and Ashaya pay for it.
        Scenario::new("Ashaya leaves tokens alone")
            .interaction(&[Card::RaiseTheAlarm])
            .battlefield(P0, &[ASHAYA, Card::Plains])
            .hand(P0, &[Card::RaiseTheAlarm, Card::Forest])
            .actions(&[
                ME.pt(ASHAYA, 2, 2),
                ME.casts(Card::RaiseTheAlarm),
                Resolve,
                ME.pt(ASHAYA, 2, 2),
            ]),
        // A creature that is a Forest taps for {G}, which casts Giant Growth.
        Scenario::new("a creature Ashaya made a Forest taps for green mana")
            .interaction(&[Card::GiantGrowth])
            .battlefield(P0, &[ASHAYA])
            .hand(P0, &[Card::GiantGrowth, Card::Forest])
            .actions(&[ME.casts(Card::GiantGrowth), Resolve, ME.pt(ASHAYA, 4, 4)]),
    ];
}
