// Generated from the card store by `just card header`: notes go below the end marker.
//! The Holodeck {7}
//! Legendary Artifact
//!
//! Once during each of your turns, you may play a permanent card you own from outside the game or
//! from your graveyard.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheHolodeck
    .abilities(&[Ability::play_from_graveyard_or_outside_each_turn(
        &GraveyardPlay {
            spells: Filter::Types(Types::PERMANENT),
            changed: &[],
        },
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SELF: &str = Card::TheHolodeck;
    const BEARS: &str = Card::GrizzlyBears;
    const FOREST: &str = Card::Forest;
    const ISLAND: &str = Card::Island;
    /// A creature for {0} in hand, so that its controller always has something to decide.
    const THOPTER: &str = Prop::ColorlessCreature;

    const BASE: Scenario = Scenario::setup()
        .battlefield(P0, &[SELF, FOREST, FOREST, FOREST, ISLAND])
        .hand(P0, &[THOPTER])
        .library(P0, &[ISLAND; 4])
        .library(P1, &[ISLAND; 4]);

    const PAIR: Scenario = Scenario::setup()
        .library(P0, &[ISLAND; 4])
        .library(P1, &[ISLAND; 4]);

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled("a creature is cast from outside the game, and then nothing more that turn")
            .battlefield(P0, &[SELF, FOREST, FOREST, ISLAND, Card::Plains])
            .battlefield(P1, &[BEARS])
            .sideboard(P0, &[BEARS, BEARS, Prop::Sorcery])
            .graveyard(P0, &[Prop::Vanilla, FOREST])
            .actions(&[
                // Passing, the hand, a creature from each place and the land, but not the sorcery.
                ME.deciding(DecisionKind::Priority, 5),
                ME.casts(BEARS),
                Resolve,
                ME.controls(BEARS, 1),
                ME.deciding(DecisionKind::Priority, 2),
            ]),
        BASE.titled(
            "a land played from outside the game is the turn's land and uses the permission",
        )
        .sideboard(P0, &[ISLAND, BEARS])
        .graveyard(P0, &[BEARS])
        .hand(P0, &[THOPTER, FOREST])
        .actions(&[
            ME.plays(ISLAND),
            ME.controls(ISLAND, 2),
            // The Forest in hand would be a second land this turn.
            ME.deciding(DecisionKind::Priority, 2),
        ]),
        BASE.titled("a card played from the graveyard uses the permission for outside the game")
            .sideboard(P0, &[BEARS])
            .graveyard(P0, &[FOREST])
            .actions(&[
                ME.plays(FOREST),
                ME.controls(FOREST, 4),
                ME.deciding(DecisionKind::Priority, 2),
            ]),
        BASE.titled("the permission returns on its controller's next turn")
            .sideboard(P0, &[BEARS, BEARS])
            .actions(&[
                ME.casts(BEARS),
                Resolve,
                advance_to(3, TurnStep::PrecombatMain),
                ME.casts(BEARS),
                Resolve,
                ME.controls(BEARS, 2),
            ]),
        PAIR.titled(
            "casting a creature beside Muldrotha with Muldrotha's permission leaves The Holodeck open for outside the game",
        )
        .interaction(&[Card::MuldrothaTheGravetide])
        .permanents(
            P0,
            &[
                Permanent::new(SELF),
                Permanent::new(Card::MuldrothaTheGravetide).sick(),
                Permanent::new(FOREST),
                Permanent::new(FOREST),
                Permanent::new(FOREST),
                Permanent::new(FOREST),
            ],
        )
        .sideboard(P0, &[BEARS])
        .graveyard(P0, &[BEARS])
        .actions(&[
            ME.casts(BEARS),
            ME.deciding(DecisionKind::ChooseObject, 2),
            ME.chooses(DecisionKind::ChooseObject, Card::MuldrothaTheGravetide),
            Resolve,
            ME.controls(BEARS, 1),
            ME.casts(BEARS),
            Resolve,
            ME.controls(BEARS, 2),
        ]),
        PAIR.titled(
            "casting a creature beside Muldrotha with The Holodeck's permission uses it up and leaves Muldrotha open",
        )
        .interaction(&[Card::MuldrothaTheGravetide])
        .permanents(
            P0,
            &[
                Permanent::new(SELF),
                Permanent::new(Card::MuldrothaTheGravetide).sick(),
                Permanent::new(FOREST),
                Permanent::new(FOREST),
                Permanent::new(FOREST),
                Permanent::new(FOREST),
                Permanent::new(ISLAND),
            ],
        )
        .hand(P0, &[THOPTER])
        .sideboard(P0, &[Prop::Vanilla])
        .graveyard(P0, &[BEARS, BEARS])
        .actions(&[
            ME.casts(BEARS),
            ME.deciding(DecisionKind::ChooseObject, 2),
            ME.chooses(DecisionKind::ChooseObject, SELF),
            Resolve,
            ME.controls(BEARS, 1),
            // Passing, the Thopter in hand and the second Bears via Muldrotha, not the sideboard card.
            ME.deciding(DecisionKind::Priority, 3),
            ME.casts(BEARS),
            Resolve,
            ME.controls(BEARS, 2),
        ]),
        PAIR.titled(
            "casting a spell beside Serra Paragon with Serra Paragon's permission gives the exile trigger and leaves The Holodeck open",
        )
        .interaction(&[Card::SerraParagon, Card::Murder])
        .permanents(
            P0,
            &[
                Permanent::new(SELF),
                Permanent::new(Card::SerraParagon).sick(),
                Permanent::new(FOREST),
                Permanent::new(FOREST),
            ],
        )
        .sideboard(P0, &[THOPTER])
        .graveyard(P0, &[BEARS])
        .battlefield(P1, &[Card::Swamp, Card::Swamp, Card::Swamp])
        .hand(P1, &[Card::Murder])
        .actions(&[
            ME.casts(BEARS),
            ME.deciding(DecisionKind::ChooseObject, 2),
            ME.chooses(DecisionKind::ChooseObject, Card::SerraParagon),
            Resolve,
            ME.casts(THOPTER),
            Resolve,
            ME.controls(THOPTER, 1),
            ME.passes(),
            THEM.casts(Card::Murder),
            THEM.targets(BEARS),
            Resolve,
            ME.has(Zone::Exile, BEARS, 1),
            ME.life(22),
        ]),
        PAIR.titled(
            "casting a spell beside Serra Paragon with The Holodeck's permission leaves Serra Paragon open and adds no exile trigger",
        )
        .interaction(&[Card::SerraParagon, Card::Murder])
        .permanents(
            P0,
            &[
                Permanent::new(SELF),
                Permanent::new(Card::SerraParagon).sick(),
                Permanent::new(FOREST),
                Permanent::new(FOREST),
            ],
        )
        .graveyard(P0, &[BEARS, THOPTER])
        .battlefield(P1, &[Card::Swamp, Card::Swamp, Card::Swamp])
        .hand(P1, &[Card::Murder])
        .actions(&[
            ME.casts(BEARS),
            ME.deciding(DecisionKind::ChooseObject, 2),
            ME.chooses(DecisionKind::ChooseObject, SELF),
            Resolve,
            ME.casts(THOPTER),
            Resolve,
            ME.controls(THOPTER, 1),
            ME.passes(),
            THEM.casts(Card::Murder),
            THEM.targets(BEARS),
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.life(20),
        ]),
        PAIR.titled(
            "playing a land beside Serra Paragon with Serra Paragon's permission gives the exile trigger and leaves The Holodeck open",
        )
        .interaction(&[Card::SerraParagon, Card::StoneRain])
        .permanents(
            P0,
            &[
                Permanent::new(SELF),
                Permanent::new(Card::SerraParagon).sick(),
            ],
        )
        .sideboard(P0, &[THOPTER])
        .graveyard(P0, &[ISLAND])
        .battlefield(P1, &[Card::Mountain, Card::Mountain, Card::Mountain])
        .hand(P1, &[Card::StoneRain])
        .actions(&[
            ME.plays(ISLAND),
            ME.deciding(DecisionKind::ChooseObject, 2),
            ME.chooses(DecisionKind::ChooseObject, Card::SerraParagon),
            ME.casts(THOPTER),
            Resolve,
            ME.controls(THOPTER, 1),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(Card::StoneRain),
            THEM.targets(ISLAND),
            Resolve,
            Resolve,
            ME.has(Zone::Exile, ISLAND, 1),
            ME.life(22),
        ]),
        PAIR.titled(
            "playing a land beside Serra Paragon with The Holodeck's permission leaves Serra Paragon open and adds no exile trigger",
        )
        .interaction(&[Card::SerraParagon, Card::StoneRain])
        .permanents(
            P0,
            &[
                Permanent::new(SELF),
                Permanent::new(Card::SerraParagon).sick(),
            ],
        )
        .graveyard(P0, &[ISLAND, THOPTER])
        .battlefield(P1, &[Card::Mountain, Card::Mountain, Card::Mountain])
        .hand(P1, &[Card::StoneRain])
        .actions(&[
            ME.plays(ISLAND),
            ME.deciding(DecisionKind::ChooseObject, 2),
            ME.chooses(DecisionKind::ChooseObject, SELF),
            ME.casts(THOPTER),
            Resolve,
            ME.controls(THOPTER, 1),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(Card::StoneRain),
            THEM.targets(ISLAND),
            Resolve,
            ME.has(Zone::Graveyard, ISLAND, 1),
            ME.life(20),
        ]),
    ];
}
