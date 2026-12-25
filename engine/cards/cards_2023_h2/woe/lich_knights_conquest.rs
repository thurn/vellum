// Generated from the card store by `just card header`: notes go below the end marker.
//! Lich-Knights' Conquest {4}{B}
//! Sorcery
//!
//! Sacrifice any number of artifacts, enchantments, and/or tokens. Return that many creature cards
//! from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static FODDER: Objects = permanents(Filter::All(&[
    Filter::AnyOf(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Types(Types::ENCHANTMENT),
        Filter::Token,
    ]),
    Filter::Whose(&Players::You),
]));

const CREATURE_CARD: Filter =
    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Not(&Filter::Token)]);

pub static CARD: CardDef = Printed::LichKnightsConquest
    .abilities(&[Ability::spell().effect(&sequence(&[
        choose_any_number(you(), FODDER, Prompt::new(Purpose::Sacrifice)),
        sacrifice(those()),
        Effect::ChooseCards {
            player: you(),
            // A sacrificed token is still in the graveyard here, and is no card.
            among: cards_in(Zone::Graveyard, &Players::You, CREATURE_CARD),
            count: Amount::ThatMany,
            limit: PickLimit::Exactly,
            prompt: Prompt::new(Purpose::Choose),
        },
        return_to_battlefield(those()),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CONQUEST: &str = Card::LichKnightsConquest;
    const BEARS: &str = Card::GrizzlyBears;
    const SPIRIT: &str = "Spirit Token";

    pub const SCENARIOS: &[Scenario] = &[
        // The sacrificed token is not a creature card, so only the Bears can return.
        Scenario::new("Lich-Knights' Conquest can't return a sacrificed creature token")
            // Spiritual Visit declares the Spirit Token.
            .interaction(&[Card::SpiritualVisit])
            .battlefield(P0, &[Card::Swamp; 5])
            .permanents(P0, &[Permanent::token(SPIRIT)])
            .hand(P0, &[CONQUEST, Card::SpiritualVisit])
            .graveyard(P0, &[BEARS])
            .actions(&[
                ME.casts(CONQUEST),
                Resolve,
                ME.picks_up_to(SPIRIT),
                ME.controls(BEARS, 1),
            ]),
    ];
}
