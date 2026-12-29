// Generated from the card store by `just card header`: notes go below the end marker.
//! Surge to Victory {4}{R}{R}
//! Sorcery
//!
//! Exile target instant or sorcery card from your graveyard. Creatures you control get +X/+0 until
//! end of turn, where X is that card's mana value. Whenever a creature you control deals combat
//! damage to a player this turn, copy the exiled card. You may cast the copy without paying its
//! mana cost.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};
pub static CARD: CardDef = Printed::SurgeToVictory
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::graveyard_card(Filter::All(&[
                instant_or_sorcery(),
                Filter::Whose(&Players::You),
            ])))
            .effect(&sequence(&[
                exile_linked(target()),
                grant_trigger(1),
                modify(
                    permanents(creature_you_control()),
                    &[Modification::plus_pt_by(
                        &Amount::ManaValue(Objects::Target(vellum_card::SpecIx::new(0))),
                        &Amount::Fixed(0),
                    )],
                    Duration::EndOfTurn,
                ),
            ])),
        Ability::triggered(
            &const {
                Trigger::deals_damage(
                    Subject::A(creature_you_control()),
                    Dealing::Combat,
                    DealtTo::Player,
                )
                .until(Duration::EndOfTurn)
            },
        )
        .effect(&may_cast_copy_free(Players::You, exiled_with_this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // Phyrexian Ingester's bonus counts a card in exile, so exiling the Bolt changes what
        // continuous effects give before "creatures you control" are chosen.
        Scenario::new("Surge to Victory exiles a card while a creature's bonus reads exile")
            .interaction(&[Card::PhyrexianIngester, Card::LightningBolt])
            .hand(P0, &[Card::SurgeToVictory])
            .battlefield(
                P0,
                &[
                    Card::PhyrexianIngester,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .graveyard(P0, &[Card::LightningBolt])
            .actions(&[
                ME.casts(Card::SurgeToVictory),
                Resolve,
                ME.pt(Card::PhyrexianIngester, 4, 3),
            ]),
    ];
}
