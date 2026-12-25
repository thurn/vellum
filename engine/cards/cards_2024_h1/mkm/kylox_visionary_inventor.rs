// Generated from the card store by `just card header`: notes go below the end marker.
//! Kylox, Visionary Inventor {5}{U}{R}
//! Legendary Creature — Lizard Artificer, 4/4
//!
//! Menace, ward {2}, haste
//! Whenever Kylox attacks, sacrifice any number of other creatures, then exile the top X cards of
//! your library, where X is their total power. You may cast any number of instant and/or sorcery
//! spells from among the exiled cards without paying their mana costs.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const OTHER_CREATURES: Objects = permanents(creature_you_control());

pub static CARD: CardDef = Printed::KyloxVisionaryInventor
    .keywords(Keywords::MENACE.union(Keywords::HASTE))
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        whenever_attacks(&sequence(&[
            choose_any_number(
                you(),
                Objects::Other(&OTHER_CREATURES),
                Prompt::new(Purpose::Sacrifice),
            ),
            sacrifice(those()),
            exile(top_of_library_amount(
                &Players::You,
                &Amount::Power(Objects::Sacrificed),
            )),
            Effect::MayCast {
                player: Players::You,
                card: Objects::Those,
                terms: &CastTerms::FREE.spells(&instant_or_sorcery()),
                free_below: None,
                copy: false,
                face: CastFace::Up,
                within_x: false,
                any_number: true,
                instead: None,
            },
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // The 2/1 is a 3/2 with Glorious Anthem and a 2/1 again in the graveyard.
        Scenario::new("Kylox reads the power a creature had as it was sacrificed")
            .interaction(&[Card::GloriousAnthem])
            .at(3, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    Card::KyloxVisionaryInventor,
                    Card::GloriousAnthem,
                    Prop::Vanilla,
                ],
            )
            .library(
                P0,
                &[Card::Island, Card::Island, Card::Island, Card::Island],
            )
            .actions(&[
                ME.attacks_with(Card::KyloxVisionaryInventor),
                ME.done_attacking(),
                Resolve,
                ME.picks_up_to(Prop::Vanilla),
                ME.has_cards(Zone::Exile, 3),
            ]),
        // Sacrificing the 2/1 exiles two cards, one of them the Giant.
        Scenario::new("Kylox casts an exiled creature card as its instant Adventure")
            .interaction(&[Card::BonecrusherGiant])
            .at(3, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::KyloxVisionaryInventor, Prop::Vanilla])
            .library(P0, &[Card::BonecrusherGiant, Card::Island, Card::Island])
            .actions(&[
                ME.attacks_with(Card::KyloxVisionaryInventor),
                ME.done_attacking(),
                Resolve,
                ME.picks_up_to(Prop::Vanilla),
                ME.chooses(DecisionKind::CastOffer, Card::BonecrusherGiant),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(18),
            ]),
    ];
}
