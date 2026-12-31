// Generated from the card store by `just card header`: notes go below the end marker.
//! Sidewinder Naga {2}{G}
//! Creature — Snake Warrior, 3/2
//!
//! As long as you control a Desert or there is a Desert card in your graveyard, this creature gets
//! +1/+0 and has trample.
// End of the generated card header.
// Provisional (unread 36cd7249b24f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SidewinderNaga
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Any(&[
            Condition::Compare(
                Amount::Count(&Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[
                        Filter::Subtype(Subtype::Desert),
                        Filter::Whose(&Players::You),
                        Filter::InZone(Zone::Battlefield),
                    ]),
                }),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            Condition::Compare(
                Amount::Count(&cards_in(
                    Zone::Graveyard,
                    &Players::You,
                    Filter::Subtype(Subtype::Desert),
                )),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
        ])),
        modifications: &[
            Modification::ModifyPt(1, 0),
            Modification::AddKeywords(Keywords::TRAMPLE),
        ],
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Planar Nexus in a graveyard is a Desert card for Sidewinder Naga")
                .interaction(&[Card::PlanarNexus])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(P0, &[Card::SidewinderNaga])
                .graveyard(P0, &[Card::PlanarNexus])
                .library(P0, &[Card::Island; 20])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::PrecombatMain,
                    },
                    Action::assert(Assertion::Pt {
                        player: P0,
                        card: Card::SidewinderNaga,
                        token: false,
                        power: 4,
                        toughness: 2,
                    }),
                    Action::assert(Assertion::PermanentState {
                        object: SnapshotRef {
                            zone: Zone::Battlefield,
                            player: P0,
                            name: Some(Card::SidewinderNaga),
                            index: 0,
                        },
                        state: vellum_scenario_types::PermanentState {
                            colors: vellum_card::Colors(16),
                            types: vellum_card::Types(4),
                            subtypes: vellum_card::Subtypes([0, 0, 0, 0, 0, 0, 0, 262144, 4096]),
                            all_creature_types: false,
                            keywords: vellum_card::Keywords(2048),
                            damage: 0,
                            attached_to: None,
                            enchanted_player: None,
                            pt: Some((4, 2)),
                        },
                    }),
                ]),
        ];
}
