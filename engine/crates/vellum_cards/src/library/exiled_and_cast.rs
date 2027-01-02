//! Cards exiled and then cast or taken back, where the owner, the caster and the source of the
//! exiled card can each be a different player or object.

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, stack};

use crate::names::{
    COAX_FROM_THE_BLIND_ETERNITIES, COUNTERSPELL, ELDRAZI_SKYSPAWNER, FOREST, GRIZZLY_BEARS,
    ISLAND, LIGHTNING_BOLT, MINDS_DILATION, MOUNTAIN, MURDER, PANHARMONICON, PLAINS, SHOCK,
    SPELL_QUELLER, SWAMP, TWINCAST,
};

/// "You may reveal an Eldrazi card you own from outside the game or choose a face-up Eldrazi
/// card you own in exile. Put that card into your hand." One card at most, from either place
/// ([CR 400.11b](https://yawgatog.com/resources/magic-rules/#R40011b)).
pub const WISHED_OR_TAKEN_FROM_EXILE: &[Scenario] = &[
    Scenario::new("an Eldrazi card comes from outside the game and only one card is taken")
        .interaction(&[ELDRAZI_SKYSPAWNER])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND])
        .hand(P0, &[COAX_FROM_THE_BLIND_ETERNITIES])
        .sideboard(P0, &[ELDRAZI_SKYSPAWNER])
        .actions(&[
            ME.casts(COAX_FROM_THE_BLIND_ETERNITIES),
            Resolve,
            ME.picks_up_to(ELDRAZI_SKYSPAWNER),
            ME.has(Zone::Hand, ELDRAZI_SKYSPAWNER, 1),
        ]),
    Scenario::new("a face-up Eldrazi card comes back from exile")
        .interaction(&[ELDRAZI_SKYSPAWNER])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND])
        .hand(P0, &[COAX_FROM_THE_BLIND_ETERNITIES])
        .exile(P0, &[ELDRAZI_SKYSPAWNER])
        .actions(&[
            ME.casts(COAX_FROM_THE_BLIND_ETERNITIES),
            Resolve,
            ME.picks_up_to(ELDRAZI_SKYSPAWNER),
            ME.has(Zone::Hand, ELDRAZI_SKYSPAWNER, 1),
            ME.has(Zone::Exile, ELDRAZI_SKYSPAWNER, 0),
        ]),
    Scenario::new("the player may take no card, and an opponent's exiled card is not offered")
        .interaction(&[ELDRAZI_SKYSPAWNER])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND])
        .hand(P0, &[COAX_FROM_THE_BLIND_ETERNITIES])
        .exile(P0, &[ELDRAZI_SKYSPAWNER])
        .exile(P1, &[ELDRAZI_SKYSPAWNER])
        .actions(&[
            ME.casts(COAX_FROM_THE_BLIND_ETERNITIES),
            Resolve,
            ME.done_picking(),
            ME.has(Zone::Hand, ELDRAZI_SKYSPAWNER, 0),
            ME.has(Zone::Exile, ELDRAZI_SKYSPAWNER, 1),
            THEM.has(Zone::Exile, ELDRAZI_SKYSPAWNER, 1),
        ]),
];

/// "When this creature enters, exile target spell with mana value 4 or less. When this creature
/// leaves the battlefield, the exiled card's owner may cast that card without paying its mana
/// cost." The two are linked abilities
/// ([CR 607.2a](https://yawgatog.com/resources/magic-rules/#R6072a)).
pub const SPELL_HELD_FOR_ITS_OWNER: &[Scenario] = &[
    Scenario::new("the owner casts the exiled spell for free when the creature dies")
        .interaction(&[MURDER])
        .battlefield(P0, &[FOREST, FOREST, SWAMP, SWAMP, SWAMP])
        .battlefield(P1, &[PLAINS, ISLAND, ISLAND])
        .hand(P0, &[GRIZZLY_BEARS, MURDER])
        .hand(P1, &[SPELL_QUELLER])
        .actions(&[
            ME.casts(GRIZZLY_BEARS),
            THEM.casts(SPELL_QUELLER),
            Resolve,
            stack(0),
            ME.has(Zone::Exile, GRIZZLY_BEARS, 1),
            ME.casts(MURDER),
            Resolve,
            Resolve,
            ME.chooses(DecisionKind::CastOffer, GRIZZLY_BEARS),
            Resolve,
            ME.controls(GRIZZLY_BEARS, 1),
        ]),
    // The ruling: if it leaves before its first ability resolves, the second does nothing, and
    // the first then exiles the spell for good.
    Scenario::new("a creature that leaves before it exiles keeps the spell in exile")
        .interaction(&[LIGHTNING_BOLT])
        .battlefield(P0, &[FOREST, FOREST, MOUNTAIN])
        .battlefield(P1, &[PLAINS, ISLAND, ISLAND])
        .hand(P0, &[GRIZZLY_BEARS, LIGHTNING_BOLT])
        .hand(P1, &[SPELL_QUELLER])
        .actions(&[
            ME.casts(GRIZZLY_BEARS),
            ME.passes(),
            THEM.casts(SPELL_QUELLER),
            Resolve,
            ME.casts(LIGHTNING_BOLT),
            ME.targets(SPELL_QUELLER),
            Resolve,
            Resolve,
            Resolve,
            stack(0),
            ME.has(Zone::Exile, GRIZZLY_BEARS, 1),
        ]),
    // A copy of a spell ceases to exist in exile
    // ([CR 707.10a](https://yawgatog.com/resources/magic-rules/#R70710a)).
    Scenario::new("an exiled copy of a spell is not there to cast")
        .interaction(&[SHOCK, TWINCAST, MURDER])
        .battlefield(P0, &[MOUNTAIN, ISLAND, ISLAND, SWAMP, SWAMP, SWAMP])
        .battlefield(P1, &[PLAINS, ISLAND, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[SHOCK, TWINCAST, MURDER])
        .hand(P1, &[COUNTERSPELL, SPELL_QUELLER])
        .actions(&[
            ME.casts(SHOCK),
            ME.targets_player(THEM),
            ME.casts(TWINCAST),
            Resolve,
            ME.targets_player(THEM),
            // Countering the original leaves the copy as the only spell.
            THEM.casts(COUNTERSPELL),
            THEM.targets(SHOCK),
            Resolve,
            ME.passes(),
            THEM.casts(SPELL_QUELLER),
            Resolve,
            ME.casts(MURDER),
            Resolve,
            Resolve,
            stack(0),
            ME.has(Zone::Graveyard, SHOCK, 1),
            THEM.life(20),
        ]),
    Scenario::new("a card that has left exile is no longer the exiled card")
        .interaction(&[ELDRAZI_SKYSPAWNER, COAX_FROM_THE_BLIND_ETERNITIES, MURDER])
        .battlefield(
            P0,
            &[
                ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, SWAMP, SWAMP, SWAMP,
            ],
        )
        .battlefield(P1, &[PLAINS, ISLAND, ISLAND])
        .hand(
            P0,
            &[ELDRAZI_SKYSPAWNER, COAX_FROM_THE_BLIND_ETERNITIES, MURDER],
        )
        .hand(P1, &[SPELL_QUELLER])
        .actions(&[
            ME.casts(ELDRAZI_SKYSPAWNER),
            THEM.casts(SPELL_QUELLER),
            Resolve,
            ME.casts(COAX_FROM_THE_BLIND_ETERNITIES),
            Resolve,
            ME.picks_up_to(ELDRAZI_SKYSPAWNER),
            ME.casts(MURDER),
            Resolve,
            Resolve,
            stack(0),
            ME.has(Zone::Hand, ELDRAZI_SKYSPAWNER, 1),
        ]),
    // CR 607.3: when a doubled enters trigger exiles two spells owned by different players, each
    // owner is offered only their own card when it leaves.
    Scenario::new("each owner is offered only their own card when two spells are exiled")
        .interaction(&[PANHARMONICON, SHOCK, MURDER])
        .battlefield(P0, &[FOREST, FOREST, SWAMP, SWAMP, SWAMP])
        .battlefield(P1, &[PANHARMONICON, PLAINS, ISLAND, ISLAND, MOUNTAIN])
        .hand(P0, &[GRIZZLY_BEARS, MURDER])
        .hand(P1, &[SPELL_QUELLER, SHOCK])
        .actions(&[
            ME.casts(GRIZZLY_BEARS),
            THEM.casts(SHOCK),
            THEM.targets_player(ME),
            THEM.casts(SPELL_QUELLER),
            Resolve,
            THEM.targets(GRIZZLY_BEARS),
            THEM.targets(SHOCK),
            Resolve,
            Resolve,
            stack(0),
            ME.has(Zone::Exile, GRIZZLY_BEARS, 1),
            THEM.has(Zone::Exile, SHOCK, 1),
            ME.casts(MURDER),
            Resolve,
            Resolve,
            ME.deciding(DecisionKind::CastOffer, 2),
            ME.chooses(DecisionKind::CastOffer, GRIZZLY_BEARS),
            THEM.deciding(DecisionKind::CastOffer, 2),
            THEM.chooses(DecisionKind::CastOffer, SHOCK),
            THEM.targets_player(ME),
            Resolve,
            Resolve,
            ME.controls(GRIZZLY_BEARS, 1),
            ME.life(18),
            ME.has(Zone::Exile, GRIZZLY_BEARS, 0),
            THEM.has(Zone::Exile, SHOCK, 0),
            THEM.has(Zone::Graveyard, SHOCK, 1),
        ]),
    // CR 607.3: when the first owner declines to cast their exiled card, the second owner is still
    // offered theirs.
    Scenario::new("the second owner is still offered their card when the first declines")
        .interaction(&[PANHARMONICON, SHOCK, MURDER])
        .battlefield(P0, &[FOREST, FOREST, SWAMP, SWAMP, SWAMP])
        .battlefield(P1, &[PANHARMONICON, PLAINS, ISLAND, ISLAND, MOUNTAIN])
        .hand(P0, &[GRIZZLY_BEARS, MURDER])
        .hand(P1, &[SPELL_QUELLER, SHOCK])
        .actions(&[
            ME.casts(GRIZZLY_BEARS),
            THEM.casts(SHOCK),
            THEM.targets_player(ME),
            THEM.casts(SPELL_QUELLER),
            Resolve,
            THEM.targets(GRIZZLY_BEARS),
            THEM.targets(SHOCK),
            Resolve,
            Resolve,
            stack(0),
            ME.casts(MURDER),
            Resolve,
            Resolve,
            ME.deciding(DecisionKind::CastOffer, 2),
            ME.answers(DecisionKind::CastOffer, Pick::Pass),
            THEM.deciding(DecisionKind::CastOffer, 2),
            THEM.chooses(DecisionKind::CastOffer, SHOCK),
            THEM.targets_player(ME),
            Resolve,
            ME.life(18),
            ME.has(Zone::Exile, GRIZZLY_BEARS, 1),
            THEM.has(Zone::Exile, SHOCK, 0),
            THEM.has(Zone::Graveyard, SHOCK, 1),
        ]),
    // CR 607.3: when a doubled enters trigger exiles two spells owned by the same player, that
    // owner is offered each of them.
    Scenario::new("one owner is offered both of their exiled spells when it leaves")
        .interaction(&[PANHARMONICON, SHOCK, MURDER])
        .battlefield(P0, &[FOREST, FOREST, MOUNTAIN, SWAMP, SWAMP, SWAMP])
        .battlefield(P1, &[PANHARMONICON, PLAINS, ISLAND, ISLAND])
        .hand(P0, &[GRIZZLY_BEARS, SHOCK, MURDER])
        .hand(P1, &[SPELL_QUELLER])
        .actions(&[
            ME.casts(GRIZZLY_BEARS),
            ME.casts(SHOCK),
            ME.targets_player(THEM),
            THEM.casts(SPELL_QUELLER),
            Resolve,
            THEM.targets(GRIZZLY_BEARS),
            THEM.targets(SHOCK),
            Resolve,
            Resolve,
            stack(0),
            ME.has(Zone::Exile, GRIZZLY_BEARS, 1),
            ME.has(Zone::Exile, SHOCK, 1),
            ME.casts(MURDER),
            Resolve,
            Resolve,
            ME.deciding(DecisionKind::CastOffer, 3),
            ME.chooses(DecisionKind::CastOffer, GRIZZLY_BEARS),
            ME.deciding(DecisionKind::CastOffer, 2),
            ME.chooses(DecisionKind::CastOffer, SHOCK),
            ME.targets_player(THEM),
            Resolve,
            Resolve,
            ME.controls(GRIZZLY_BEARS, 1),
            THEM.life(18),
            ME.has(Zone::Exile, GRIZZLY_BEARS, 0),
            ME.has(Zone::Exile, SHOCK, 0),
            ME.has(Zone::Graveyard, SHOCK, 1),
        ]),
];

/// "Whenever an opponent casts their first spell each turn, that player exiles the top card of
/// their library. If it's a nonland card, you may cast it without paying its mana cost." The
/// cast happens as the ability resolves
/// ([CR 608.2g](https://yawgatog.com/resources/magic-rules/#R6082g)).
pub const EXILED_FROM_THE_CASTER: &[Scenario] = &[
    Scenario::new("the top card of the caster's library is cast by the trigger's controller")
        .interaction(&[SHOCK])
        .battlefield(P0, &[MINDS_DILATION])
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN])
        .hand(P1, &[SHOCK, SHOCK])
        .library(P1, &[GRIZZLY_BEARS, ISLAND])
        .at(2, P1, TurnStep::PrecombatMain)
        .actions(&[
            THEM.casts(SHOCK),
            THEM.targets_player(ME),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, GRIZZLY_BEARS),
            Resolve,
            ME.controls(GRIZZLY_BEARS, 1),
            Resolve,
            // The second spell of the turn is not the first.
            THEM.casts(SHOCK),
            THEM.targets_player(ME),
            ME.life(16),
            THEM.has(Zone::Exile, ISLAND, 0),
        ]),
    Scenario::new("a card that is not cast stays in exile")
        .interaction(&[SHOCK])
        .battlefield(P0, &[MINDS_DILATION])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[SHOCK])
        .library(P1, &[GRIZZLY_BEARS, ISLAND])
        .at(2, P1, TurnStep::PrecombatMain)
        .actions(&[
            THEM.casts(SHOCK),
            THEM.targets_player(ME),
            Resolve,
            ME.answers(DecisionKind::CastOffer, Pick::Pass),
            THEM.has(Zone::Exile, GRIZZLY_BEARS, 1),
        ]),
    Scenario::new("an exiled land is not offered")
        .interaction(&[SHOCK])
        .battlefield(P0, &[MINDS_DILATION])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[SHOCK])
        .library(P1, &[ISLAND])
        .at(2, P1, TurnStep::PrecombatMain)
        .actions(&[
            THEM.casts(SHOCK),
            THEM.targets_player(ME),
            Resolve,
            stack(1),
            THEM.has(Zone::Exile, ISLAND, 1),
        ]),
    Scenario::new("an empty library exiles nothing")
        .interaction(&[SHOCK])
        .battlefield(P0, &[MINDS_DILATION])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[SHOCK])
        .library(P1, &[])
        .at(2, P1, TurnStep::PrecombatMain)
        .actions(&[
            THEM.casts(SHOCK),
            THEM.targets_player(ME),
            Resolve,
            stack(1),
        ]),
    Scenario::new("each of two opponents exiles from their own library in one turn")
        .interaction(&[SHOCK])
        .seats(3)
        .battlefield(P0, &[MINDS_DILATION])
        .battlefield(P1, &[MOUNTAIN])
        .battlefield(P2, &[MOUNTAIN])
        .hand(P1, &[SHOCK])
        .hand(P2, &[SHOCK])
        .library(P1, &[ISLAND])
        .library(P2, &[FOREST])
        .at(2, P1, TurnStep::PrecombatMain)
        .actions(&[
            THEM.casts(SHOCK),
            THEM.targets_player(ME),
            Resolve,
            Resolve,
            THEM.passes(),
            Player(P2).casts(SHOCK),
            Player(P2).targets_player(ME),
            Resolve,
            Player(P1).has(Zone::Exile, ISLAND, 1),
            Player(P2).has(Zone::Exile, FOREST, 1),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (COAX_FROM_THE_BLIND_ETERNITIES, WISHED_OR_TAKEN_FROM_EXILE),
    (SPELL_QUELLER, SPELL_HELD_FOR_ITS_OWNER),
    (MINDS_DILATION, EXILED_FROM_THE_CASTER),
];
