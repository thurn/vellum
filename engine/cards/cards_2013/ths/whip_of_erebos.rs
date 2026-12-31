// Generated from the card store by `just card header`: notes go below the end marker.
//! Whip of Erebos {2}{B}{B}
//! Legendary Enchantment Artifact
//!
//! Creatures you control have lifelink.
//! {2}{B}{B}, {T}: Return target creature card from your graveyard to the battlefield. It gains
//! haste. Exile it at the beginning of the next end step. If it would leave the battlefield, exile
//! it instead of putting it anywhere else. Activate only as a sorcery.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WhipOfErebos
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::LIFELINK)],
        }),
        Ability::activated(Cost::of(mana("{2}{B}{B}"), &[CostPart::TAP]))
            .as_a_sorcery()
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                creature(),
                Filter::Whose(&Players::You),
            ])))
            .effect(&sequence(&[
                return_to_battlefield(target()),
                modify(
                    those(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::Indefinite,
                ),
                delay_with(2, those()),
                exile_instead_if_it_leaves(those()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&exile(carried_object())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("A creature returned by Whip of Erebos is exiled instead of dying")
                .interaction(&[Card::Terror, Card::SilvercoatLion])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(P0, &[Card::Swamp, Card::Swamp])
                .hand(P0, &[Card::Terror])
                .library(P0, &[Card::Island; 20])
                .battlefield(
                    P1,
                    &[
                        Card::WhipOfErebos,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                    ],
                )
                .graveyard(P1, &[Card::SilvercoatLion])
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::activate(P1, Card::WhipOfErebos, 1),
                    Action::pass(P1),
                    Action::pass(P0),
                    Action::cast(P0, Card::Terror),
                    Action::AdvanceTo {
                        turn: 2,
                        step: TurnStep::EndOfCombat,
                    },
                    Action::assert(Assertion::Life {
                        player: P0,
                        life: 20,
                    }),
                    Action::assert(Assertion::Life {
                        player: P1,
                        life: 20,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some(Card::Terror),
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Exile,
                        card: Some(Card::SilvercoatLion),
                        count: 0,
                    }),
                    Action::assert(Assertion::Count {
                        player: P1,
                        zone: Zone::Exile,
                        card: Some(Card::SilvercoatLion),
                        count: 1,
                    }),
                ]),
        ];
}
