// Generated from the card store by `just card header`: notes go below the end marker.
//! Danitha, Benalia's Hope {4}{W}
//! Legendary Creature — Human Knight, 4/4
//!
//! First strike, vigilance, lifelink
//! When Danitha enters, you may put an Aura or Equipment card from your hand or graveyard onto the
//! battlefield attached to Danitha.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const GEAR: Filter = Filter::AnyOf(&[
    Filter::Subtype(Subtype::Aura),
    Filter::Subtype(Subtype::Equipment),
]);

pub static CARD: CardDef = Printed::DanithaBenaliasHope
    .keywords(
        Keywords::FIRST_STRIKE
            .union(Keywords::LIFELINK)
            .union(Keywords::VIGILANCE),
    )
    .abilities(&[when_enters(&sequence(&[
        may_choose(
            you(),
            Objects::And(
                &cards_in(Zone::Hand, &Players::You, GEAR),
                &cards_in(Zone::Graveyard, &Players::You, GEAR),
            ),
            Prompt::new(Purpose::Choose)
                .most(1)
                .places(Place::Battlefield, Place::None),
        ),
        for_each_object(
            those(),
            &put_onto_attached(
                &onto_battlefield(Objects::Each),
                &Filter::OneOf(&Objects::This),
            ),
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Danitha returns Nimbus Wings from the graveyard attached to her")
            .interaction(&[Card::NimbusWings])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .hand(P0, &[Card::DanithaBenaliasHope])
            .graveyard(P0, &[Card::NimbusWings])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::DanithaBenaliasHope),
                Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: Card::DanithaBenaliasHope,
                    token: false,
                    power: 5,
                    toughness: 6,
                }),
                Action::assert(Assertion::PermanentState {
                    object: SnapshotRef {
                        zone: Zone::Battlefield,
                        player: P0,
                        name: Some(Card::DanithaBenaliasHope),
                        index: 0,
                    },
                    state: vellum_scenario_types::PermanentState {
                        colors: vellum_card::Colors(1),
                        types: vellum_card::Types(4),
                        subtypes: vellum_card::Subtypes([
                            0,
                            0,
                            0,
                            0,
                            288_230_376_151_711_744,
                            32_768,
                            0,
                            0,
                            0,
                        ]),
                        all_creature_types: false,
                        keywords: vellum_card::Keywords(5377),
                        damage: 0,
                        attached_to: None,
                        enchanted_player: None,
                        pt: Some((5, 6)),
                    },
                }),
            ]),
        Scenario::new("Danitha puts Gorgon Flail from hand onto the battlefield attached to her")
            .interaction(&[Card::GorgonFlail])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .hand(P0, &[Card::GorgonFlail, Card::DanithaBenaliasHope])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::cast(P0, Card::DanithaBenaliasHope),
                Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: Card::DanithaBenaliasHope,
                    token: false,
                    power: 5,
                    toughness: 5,
                }),
                Action::assert(Assertion::PermanentState {
                    object: SnapshotRef {
                        zone: Zone::Battlefield,
                        player: P0,
                        name: Some(Card::DanithaBenaliasHope),
                        index: 0,
                    },
                    state: vellum_scenario_types::PermanentState {
                        colors: vellum_card::Colors(1),
                        types: vellum_card::Types(4),
                        subtypes: vellum_card::Subtypes([
                            0,
                            0,
                            0,
                            0,
                            288_230_376_151_711_744,
                            32_768,
                            0,
                            0,
                            0,
                        ]),
                        all_creature_types: false,
                        keywords: vellum_card::Keywords(8_393_729),
                        damage: 0,
                        attached_to: None,
                        enchanted_player: None,
                        pt: Some((5, 5)),
                    },
                }),
            ]),
    ];
}
