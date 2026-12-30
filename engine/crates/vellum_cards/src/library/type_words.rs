//! "For each supertype, card type, and subtype it has" ([`vellum_card::Amount::TypeWordCount`]),
//! counted as the effect applies ([CR 608.2h]): "the answer is determined only once, when the
//! effect is applied."
//!
//! [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h

use vellum_engine::DecisionKind;
use vellum_engine::card::Subtype;
use vellum_scenario::{P0, Scenario};
use vellum_scenario_types::{ME, Permanent, Resolve};

use super::multiplayer::REKI;
use crate::{names, props};

const EMBIGGEN: &str = names::EMBIGGEN;
/// A token of Gingerbrute, an Artifact Creature — Food Golem, 1/1, which Ginger creates.
const GINGERBRUTE: &str = names::GINGERBRUTE;
const GINGER: &str = names::GINGER_QUEEN_OF_SWEETS;
/// A creature of no interest, so the target is a choice.
const OTHER: &str = props::VANILLA.card;
/// A changeling is every creature type, so Brushwagg too.
const CHANGELING: &str = names::CHANGELING_OUTCAST;
/// Gives a player's creatures +0/+1 and every creature type until end of turn.
const SHIELDS: &str = names::SHIELDS_OF_VELIS_VEL;

/// "{1}: Choose a creature type other than Wall. Target creature becomes that type."
const SELECTION: &str = names::UNNATURAL_SELECTION;
/// Its controller's creatures are the type chosen for it in addition to their other types.
const ADAPTATION: &str = names::ARCANE_ADAPTATION;

/// The words of a token's type line and of a legendary creature's count, and being a token
/// doesn't.
const EVERY_WORD: &[Scenario] = &[
    Scenario::new("Embiggen counts an artifact creature token's card types and subtypes")
        .interaction(&[GINGER, GINGERBRUTE])
        .battlefield(P0, &[names::FOREST])
        .permanents(P0, &[Permanent::token(GINGERBRUTE)])
        .graveyard(P0, &[GINGER])
        .hand(P0, &[EMBIGGEN])
        .actions(&[ME.casts(EMBIGGEN), Resolve, ME.token_pt(GINGERBRUTE, 5, 5)]),
    Scenario::new("Embiggen counts a legendary creature's supertype and can't aim at a changeling")
        .interaction(&[REKI, CHANGELING])
        .battlefield(P0, &[names::FOREST, REKI, CHANGELING, OTHER])
        .hand(P0, &[EMBIGGEN])
        .actions(&[
            ME.casts(EMBIGGEN),
            ME.deciding(DecisionKind::Target, 2),
            ME.targets(REKI),
            Resolve,
            ME.pt(REKI, 5, 6),
        ]),
];

/// The bonus is found once, and a target that has become a Brushwagg is illegal.
const AS_IT_RESOLVES: &[Scenario] = &[
    Scenario::new("Embiggen's bonus stays when the creature's types change later")
        .interaction(&[REKI, SHIELDS])
        .battlefield(P0, &[names::FOREST, names::PLAINS, REKI, OTHER])
        .hand(P0, &[EMBIGGEN, SHIELDS])
        .actions(&[
            ME.casts(EMBIGGEN),
            ME.targets(REKI),
            Resolve,
            ME.pt(REKI, 5, 6),
            ME.casts(SHIELDS),
            ME.targets_player(ME),
            Resolve,
            ME.pt(REKI, 5, 7),
        ]),
    Scenario::new("Embiggen does nothing to a creature that became a Brushwagg")
        .interaction(&[REKI, SHIELDS])
        .battlefield(P0, &[names::FOREST, names::PLAINS, REKI, OTHER])
        .hand(P0, &[EMBIGGEN, SHIELDS])
        .actions(&[
            ME.casts(EMBIGGEN),
            ME.targets(REKI),
            ME.casts(SHIELDS),
            ME.targets_player(ME),
            Resolve,
            Resolve,
            ME.pt(REKI, 1, 3),
        ]),
];

/// A creature type that an effect gives counts whether or not a card of the game names it.
const UNNAMED_TYPE: &[Scenario] = &[
    Scenario::new("Embiggen counts a creature type that no card of the game names")
        .interaction(&[REKI, SELECTION])
        .battlefield(P0, &[names::FOREST, names::ISLAND, SELECTION, REKI, OTHER])
        .hand(P0, &[EMBIGGEN])
        .actions(&[
            ME.activates(SELECTION, 0),
            ME.targets(REKI),
            Resolve,
            ME.chooses_named("Another creature type"),
            ME.has_subtype(REKI, Subtype::Human, false),
            ME.casts(EMBIGGEN),
            ME.targets(REKI),
            Resolve,
            ME.pt(REKI, 4, 5),
        ]),
    Scenario::new("Embiggen counts a creature type no card names beside the creature's own")
        .interaction(&[REKI, ADAPTATION])
        .battlefield(
            P0,
            &[
                names::FOREST,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                REKI,
                OTHER,
            ],
        )
        .hand(P0, &[ADAPTATION, EMBIGGEN])
        .actions(&[
            ME.casts(ADAPTATION),
            Resolve,
            ME.chooses_named("Another creature type"),
            ME.has_subtype(REKI, Subtype::Human, true),
            ME.casts(EMBIGGEN),
            ME.targets(REKI),
            Resolve,
            ME.pt(REKI, 6, 7),
        ]),
];

/// This module's scenarios by the card that has the effect.
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (EMBIGGEN, EVERY_WORD),
    (EMBIGGEN, AS_IT_RESOLVES),
    (EMBIGGEN, UNNAMED_TYPE),
];
