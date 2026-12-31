// Generated from the card store by `just card header`: notes go below the end marker.
//! Tatsumasa, the Dragon's Fang {6}
//! Legendary Artifact — Equipment
//!
//! Equipped creature gets +5/+5.
//! {6}, Exile Tatsumasa: Create a 5/5 blue Dragon Spirit creature token with flying. Return
//! Tatsumasa to the battlefield under its owner's control when that token dies.
//! Equip {3}
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static DRAGON_SPIRIT: CardDef = Token::DragonSpiritToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::TatsumasaTheDragonsFang
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(5, 5)],
        }),
        Ability::activated(Cost::of(mana("{6}"), &[CostPart::EXILE])).effect(&sequence(&[
            create_tokens(you(), &DRAGON_SPIRIT, 1),
            delay_with(2, those()),
        ])),
        Ability::triggered(
            &Trigger::of(
                TriggerEvent::Dies,
                vellum_card::Subject::Carried(Filter::Any),
            )
            .next(),
        )
        .effect(&put_onto_battlefield(&onto_battlefield(Objects::ThisIn(
            Zone::Exile,
        )))),
        Ability::equip(mana("{3}")),
    ])
    .card()
    .creating(&[&DRAGON_SPIRIT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FANG: &str = Card::TatsumasaTheDragonsFang;
    const WRATH: &str = Card::WrathOfGod;
    const TOKEN: &str = super::DRAGON_SPIRIT.name;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Tatsumasa returns from exile when its Dragon Spirit dies")
            .interaction(&[WRATH])
            .battlefield(P0, &[Card::Plains; 10])
            .permanents(P0, &[Permanent::new(FANG)])
            .hand(P0, &[WRATH])
            .actions(&[
                ME.activates(FANG, 1),
                Resolve,
                ME.has(Zone::Exile, FANG, 1),
                ME.token_pt(TOKEN, 5, 5),
                ME.casts(WRATH),
                Resolve,
                Resolve,
                ME.controls(TOKEN, 0),
                ME.controls(FANG, 1),
            ]),
        Scenario::new("Tatsumasa returns when the Dragon Spirit token it created is destroyed")
            .interaction(&[Card::Murder])
            .seed(0)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::TatsumasaTheDragonsFang,
                ],
            )
            .hand(P0, &[Card::Murder])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::pass(P0),
                Action::pass(P0),
                Action::activate(P0, Card::TatsumasaTheDragonsFang, 1),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P0),
                Action::cast(P0, Card::Murder),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::End,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::TatsumasaTheDragonsFang,
                    count: 1,
                }),
                Action::assert(Assertion::Count {
                    player: P0,
                    zone: Zone::Graveyard,
                    card: Some(Card::Murder),
                    count: 1,
                }),
            ]),
    ];
}
