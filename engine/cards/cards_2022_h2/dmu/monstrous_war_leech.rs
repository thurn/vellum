// Generated from the card store by `just card header`: notes go below the end marker.
//! Monstrous War-Leech {3}{B}
//! Creature — Leech Horror, */*
//!
//! Kicker {U} (You may pay an additional {U} as you cast this spell.)
//! As this creature enters, if it was kicked, mill four cards. (To mill a card, put the top card of
//! your library into your graveyard.)
//! Monstrous War-Leech's power and toughness are each equal to the greatest mana value among cards
//! in your graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_GRAVEYARD: Objects = cards_in(Zone::Graveyard, &Players::You, Filter::Any);

const GREATEST_MANA_VALUE: Amount = Amount::Greatest(Stat::ManaValue, &YOUR_GRAVEYARD);

pub static CARD: CardDef = Printed::MonstrousWarLeech
    .abilities(&[
        Ability::replacing(&Replacement::this_enters(Rewrite::Also))
            .only_if(&Condition::Paid(CastingKind::Kicker))
            .effect(&mill(you(), 4)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(&GREATEST_MANA_VALUE, &GREATEST_MANA_VALUE)],
        }),
    ])
    .casting(&[CastingOption::Kicker {
        cost: mana("{U}"),
        min_x: 0,
        parts: &[],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Kicked Monstrous War-Leech counts the cards it milled")
                .hand(P0, &[Card::MonstrousWarLeech])
                .battlefield(
                    P0,
                    &[
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Island,
                    ],
                )
                .library(
                    P0,
                    &[
                        Card::Counterspell,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                    ],
                )
                .actions(&[
                    Action::Cast {
                        player: P0,
                        card: Card::MonstrousWarLeech,
                        face: FaceIx::FRONT,
                        costs: Castings::only(0),
                    },
                    Resolve,
                    ME.has_cards(Zone::Graveyard, 4),
                    ME.pt(Card::MonstrousWarLeech, 2, 2),
                ]),
        ];
}
