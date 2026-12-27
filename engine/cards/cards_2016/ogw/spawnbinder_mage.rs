// Generated from the card store by `just card header`: notes go below the end marker.
//! Spawnbinder Mage {3}{W}
//! Creature — Human Wizard Ally, 2/4
//!
//! Cohort — {T}, Tap an untapped Ally you control: Tap target creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::SpawnbinderMage
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Ally),
                    Filter::Whose(&Players::You),
                ]),
                other: false,
                measure: Measure::Count(1),
            },
        ),
    ]))
    .target(&TargetSpec::creature())
    .effect(&Effect::Tap(target()))])
    .flavor_words(&[FlavorWord::new(0, "Cohort")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MAGE: &str = Card::SpawnbinderMage;
    const CLERIC: &str = Card::OnduWarCleric;
    const ACOLYTE: &str = Card::StoneforgeAcolyte;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("A newly arrived Ally can help pay for cohort")
            .interaction(&[CLERIC, ACOLYTE])
            .permanents(
                P0,
                &[
                    Permanent::new(MAGE),
                    Permanent::new(CLERIC).sick(),
                    Permanent::new(ACOLYTE),
                ],
            )
            .battlefield(P1, &[Prop::Flier, CLERIC])
            .actions(&[
                ME.activates(MAGE, 0),
                ME.targets(Prop::Flier),
                ME.deciding(DecisionKind::ChooseObject, 2),
                ME.picks(CLERIC),
                ME.tapped(MAGE, 1),
                ME.tapped(CLERIC, 1),
                ME.tapped(ACOLYTE, 0),
                THEM.tapped(CLERIC, 0),
                THEM.tapped(Prop::Flier, 0),
                Resolve,
                THEM.tapped(Prop::Flier, 1),
            ]),
        Scenario::new("The Mage cannot pay both taps by itself")
            .hand(P0, &[Card::Plains])
            .battlefield(P0, &[MAGE, Prop::Vanilla])
            .battlefield(P1, &[MAGE])
            // The only choices are passing and playing the Plains.
            .actions(&[ME.deciding(DecisionKind::Priority, 2)]),
    ];
}
