// Generated from the card store by `just card header`: notes go below the end marker.
//! Glimpse the Cosmos {1}{U}
//! Sorcery
//!
//! Look at the top three cards of your library. Put one of them into your hand and the rest on the
//! bottom of your library in any order.
//! As long as you control a Giant, you may cast this card from your graveyard by paying {U} rather
//! than paying its mana cost. If you cast this card this way and it would be put into your
//! graveyard, exile it instead.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "You control a Giant".
const YOU_CONTROL_A_GIANT: Condition = Condition::Compare(
    Amount::Count(&permanents(Filter::All(&[
        Filter::Subtype(Subtype::Giant),
        yours(),
    ]))),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::GlimpseTheCosmos
    .abilities(&[Ability::spell().effect(&dig(you(), 3, taken_into_hand(1), LibraryOrder::Any))])
    .casting(&[CastingOption::FromGraveyardAltExiled {
        only_if: &YOU_CONTROL_A_GIANT,
        cost: mana("{U}"),
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GLIMPSE: &str = Card::GlimpseTheCosmos;
    const GIANT: &str = Card::HillGiant;
    const LIBRARY: &[&str] = &[Card::Plains, Card::Swamp, Card::Forest, Card::Mountain];
    /// Cast from its owner's graveyard for {U}.
    const FROM_GRAVEYARD: Action = Action::Cast {
        player: P0,
        card: GLIMPSE,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("cast from the graveyard for one blue mana it is exiled as it resolves")
            .interaction(&[GIANT])
            .battlefield(P0, &[GIANT, Card::Island])
            .graveyard(P0, &[GLIMPSE])
            .library(P0, LIBRARY)
            .actions(&[
                FROM_GRAVEYARD,
                ME.tapped(Card::Island, 1),
                Resolve,
                ME.picks(Card::Swamp),
                // The other two go to the bottom in an order of the player's choosing.
                ME.picks(Card::Plains),
                ME.has(Zone::Hand, Card::Swamp, 1),
                ME.has(Zone::Exile, GLIMPSE, 1),
                ME.has(Zone::Graveyard, GLIMPSE, 0),
            ]),
        Scenario::new("cast from the graveyard and countered it is exiled")
            .interaction(&[GIANT])
            .battlefield(P0, &[GIANT, Card::Island])
            .graveyard(P0, &[GLIMPSE])
            .battlefield(P1, &[Card::Island, Card::Island])
            .hand(P1, &[Prop::Instant])
            .actions(&[
                FROM_GRAVEYARD,
                THEM.casts(Prop::Instant),
                THEM.has(Zone::Graveyard, Prop::Instant, 1),
                ME.has(Zone::Exile, GLIMPSE, 1),
                ME.has(Zone::Graveyard, GLIMPSE, 0),
            ]),
        // Only passing is left: the opponent's Giant is not one its owner controls, and nothing
        // else lets the card be cast from there.
        Scenario::new("an opponent's Giant does not let it be cast from the graveyard")
            .interaction(&[GIANT])
            .battlefield(P0, &[Prop::GreenCreature, Card::Island, Card::Island])
            .battlefield(P1, &[GIANT])
            .graveyard(P0, &[GLIMPSE])
            .hand(P0, &[Prop::ColorlessCreature])
            .actions(&[ME.deciding(DecisionKind::Priority, 2)]),
        Scenario::new("cast from the hand it costs its mana cost and goes to the graveyard")
            .interaction(&[GIANT])
            .battlefield(P0, &[GIANT, Card::Island, Card::Island])
            .hand(P0, &[GLIMPSE])
            .library(P0, LIBRARY)
            .actions(&[
                ME.casts(GLIMPSE),
                ME.tapped(Card::Island, 2),
                Resolve,
                ME.picks(Card::Plains),
                ME.picks(Card::Swamp),
                ME.has(Zone::Graveyard, GLIMPSE, 1),
                ME.has(Zone::Exile, GLIMPSE, 0),
            ]),
    ];
}
