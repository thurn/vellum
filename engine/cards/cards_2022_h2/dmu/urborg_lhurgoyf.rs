// Generated from the card store by `just card header`: notes go below the end marker.
//! Urborg Lhurgoyf {1}{G}
//! Creature — Lhurgoyf, */1+*
//!
//! Kicker {U} and/or {B} (You may pay an additional {U} and/or {B} as you cast this spell.)
//! As this creature enters, mill three cards for each time it was kicked.
//! Urborg Lhurgoyf's power is equal to the number of creature cards in your graveyard and its
//! toughness is equal to that number plus 1.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURE_CARDS: Amount = Amount::Count(&cards_in(
    Zone::Graveyard,
    &Players::You,
    Filter::Types(Types::CREATURE),
));

pub static CARD: CardDef = Printed::UrborgLhurgoyf
    .abilities(&[
        Ability::replacing(&Replacement::this_enters(Rewrite::Also)).effect(&Effect::Mill {
            player: Players::You,
            count: Amount::Times(3, &Amount::Paid(PaidAmount::TimesKicked)),
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(&CREATURE_CARDS, &Amount::Plus(1, &CREATURE_CARDS))],
        }),
    ])
    .casting(&[
        CastingOption::Kicker {
            cost: mana("{U}"),
            min_x: 0,
            parts: &[],
        },
        CastingOption::Kicker {
            cost: mana("{B}"),
            min_x: 0,
            parts: &[],
        },
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Urborg Lhurgoyf kicked twice mills six before it arrives")
                .hand(P0, &[Card::UrborgLhurgoyf])
                .battlefield(P0, &[Card::Forest, Card::Forest, Card::Island, Card::Swamp])
                .library(
                    P0,
                    &[
                        Prop::GreenCreature,
                        Prop::GreenCreature,
                        Prop::GreenCreature,
                        Prop::GreenCreature,
                        Prop::GreenCreature,
                        Prop::GreenCreature,
                        Card::Forest,
                    ],
                )
                .actions(&[
                    Action::Cast {
                        player: P0,
                        card: Card::UrborgLhurgoyf,
                        face: FaceIx::FRONT,
                        costs: Castings::only(0).with(1),
                    },
                    Resolve,
                    ME.has_cards(Zone::Graveyard, 6),
                    ME.pt(Card::UrborgLhurgoyf, 6, 7),
                ]),
        ];
}
