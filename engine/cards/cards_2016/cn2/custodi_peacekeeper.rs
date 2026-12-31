// Generated from the card store by `just card header`: notes go below the end marker.
//! Custodi Peacekeeper {2}{W}
//! Creature — Human Cleric, 2/3
//!
//! Reveal this card as you draft it and note how many cards you've drafted this draft round,
//! including this card.
//! {W}, {T}: Tap target creature with power less than or equal to the highest number you noted for
//! cards named Custodi Peacekeeper.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CustodiPeacekeeper
    .abilities(&[
        Ability::drafting(&Drafting::RevealAndNotePickNumber),
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Stat {
                    stat: Stat::Power,
                    cmp: Comparison::AtMost,
                    value: StatValue::Amount(&Amount::HighestNotedInDraft(
                        Card::CustodiPeacekeeper,
                    )),
                },
            ])))
            .effect(&Effect::Tap(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PEACEKEEPER: &str = Card::CustodiPeacekeeper;
    const PLAINS: &str = Card::Plains;
    const BEARS: &str = Card::GrizzlyBears;
    const GIANT: &str = Card::HillGiant;
    const THOPTER: &str = Card::Ornithopter;

    const fn noted(highest: u16) -> DraftNotes {
        DraftNotes {
            card: Card::CustodiPeacekeeper,
            highest,
            ..DraftNotes::NONE
        }
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Without a draft, Custodi Peacekeeper can tap a creature with power 0")
            .battlefield(P0, &[PEACEKEEPER, PLAINS])
            .battlefield(P1, &[THOPTER, BEARS])
            .actions(&[
                ME.activates(PEACEKEEPER, 1),
                Resolve,
                THEM.tapped(THOPTER, 1),
                THEM.tapped(BEARS, 0),
            ]),
        // Itself, the Ornithopter and the Bears, but not the Hill Giant.
        Scenario::new("It taps a creature with power up to the highest number noted")
            .noted_draft(P0, &[noted(2)])
            .noted_draft(P1, &[noted(9)])
            .battlefield(P0, &[PEACEKEEPER, PLAINS])
            .battlefield(P1, &[THOPTER, BEARS, GIANT])
            .actions(&[
                ME.activates(PEACEKEEPER, 1),
                ME.deciding(DecisionKind::Target, 3),
                ME.targets(BEARS),
                Resolve,
                THEM.tapped(BEARS, 1),
                THEM.tapped(GIANT, 0),
            ]),
        Scenario::new("A creature that outgrows the number noted is not tapped")
            .interaction(&[Card::GiantGrowth])
            .noted_draft(P0, &[noted(2)])
            .battlefield(P0, &[PEACEKEEPER, PLAINS])
            .battlefield(P1, &[BEARS, Card::Forest])
            .hand(P1, &[Card::GiantGrowth])
            .actions(&[
                ME.activates(PEACEKEEPER, 1),
                ME.targets(BEARS),
                THEM.casts(Card::GiantGrowth),
                THEM.targets(BEARS),
                Resolve,
                stack(0),
                THEM.pt(BEARS, 5, 5),
                THEM.tapped(BEARS, 0),
            ]),
        Scenario::new("A stolen Custodi Peacekeeper reads the number its new controller noted")
            .interaction(&[Card::ActOfTreason])
            .seats(3)
            .noted_draft(P0, &[noted(3)])
            .noted_draft(P1, &[noted(1)])
            .noted_draft(P2, &[noted(9)])
            .battlefield(
                P0,
                &[Card::Mountain, Card::Mountain, Card::Mountain, PLAINS],
            )
            .hand(P0, &[Card::ActOfTreason])
            .battlefield(P1, &[PEACEKEEPER])
            .battlefield(P2, &[GIANT, Card::AirElemental])
            .actions(&[
                ME.casts(Card::ActOfTreason),
                ME.targets(PEACEKEEPER),
                Resolve,
                ME.activates(PEACEKEEPER, 1),
                ME.deciding(DecisionKind::Target, 2),
                ME.targets(GIANT),
                Resolve,
                Player(P2).tapped(GIANT, 1),
            ]),
    ];
}
