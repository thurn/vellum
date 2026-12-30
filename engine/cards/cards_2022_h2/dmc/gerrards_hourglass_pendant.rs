// Generated from the card store by `just card header`: notes go below the end marker.
//! Gerrard's Hourglass Pendant {1}
//! Legendary Artifact
//!
//! Flash
//! If a player would begin an extra turn, that player skips that turn instead.
//! {4}, {T}, Exile Gerrard's Hourglass Pendant: Return to the battlefield tapped all artifact,
//! creature, enchantment, and land cards in your graveyard that were put there from the battlefield
//! this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

static CARDS_LOST_THIS_TURN: PutOnto = PutOnto {
    tapped: true,
    ..onto_battlefield(cards_in(
        Zone::Graveyard,
        &Players::You,
        Filter::All(&[
            Filter::Types(
                Types::ARTIFACT
                    .union(Types::CREATURE)
                    .union(Types::ENCHANTMENT)
                    .union(Types::LAND),
            ),
            Filter::PutIntoGraveyardThisTurn {
                from: Some(Zone::Battlefield),
            },
        ]),
    ))
};

pub static CARD: CardDef = Printed::GerrardsHourglassPendant
    .keywords(Keywords::FLASH)
    .abilities(&[
        Ability::replacing(&Replacement::skips_extra_turns(Players::EachPlayer)),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP, CostPart::EXILE]))
            .effect(&put_onto_battlefield(&CARDS_LOST_THIS_TURN)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PENDANT: &str = Card::GerrardsHourglassPendant;
    const WALK: &str = Card::TimeWalk;
    const MURDER: &str = Card::Murder;
    const BEARS: &str = Card::GrizzlyBears;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("an extra turn is skipped and the next player's turn begins")
            .interaction(&[WALK])
            .battlefield(P1, &[PENDANT])
            .battlefield(P0, &[Card::Island, Card::Island])
            .hand(P0, &[WALK])
            .library(P0, &[Card::Island; 3])
            .library(P1, &[Card::Island; 3])
            .actions(&[
                ME.casts(WALK),
                Resolve,
                advance_to(2, TurnStep::PrecombatMain),
                THEM.has_cards(Zone::Hand, 1),
                ME.has_cards(Zone::Hand, 0),
            ]),
        Scenario::new("only cards put into your graveyard from the battlefield return, tapped")
            .interaction(&[MURDER])
            .battlefield(
                P0,
                &[
                    PENDANT,
                    BEARS,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .graveyard(P0, &[Prop::Flier])
            .hand(P0, &[MURDER])
            .actions(&[
                ME.casts(MURDER),
                Resolve,
                ME.has(Zone::Graveyard, BEARS, 1),
                ME.activates(PENDANT, 1),
                Resolve,
                ME.has(Zone::Exile, PENDANT, 1),
                ME.controls(BEARS, 1),
                ME.tapped(BEARS, 1),
                ME.has(Zone::Graveyard, Prop::Flier, 1),
            ]),
    ];
}
