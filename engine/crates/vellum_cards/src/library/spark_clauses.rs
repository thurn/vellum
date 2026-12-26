//! Clauses of War of the Spark's cards that needed their own support: creatures that each deal
//! damage to themselves at once, the order of copies of several spells ([CR 405.3]), "defending
//! player" after combat damage ([CR 508.5]), an attack on each of a player's planeswalkers
//! ([CR 508.3b]), a prevention of damage that lasts until a player's next turn, "for each
//! planeswalker destroyed this way", and up to five counters removed from a permanent or player.
//!
//! [CR 405.3]: https://yawgatog.com/resources/magic-rules/#R4053
//! [CR 508.5]: https://yawgatog.com/resources/magic-rules/#R5085
//! [CR 508.3b]: https://yawgatog.com/resources/magic-rules/#R5083b

use vellum_card::FaceIx;
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Pick, Scenario};
use vellum_scenario_types::{Action, Counters, ME, Resolve, THEM, advance_to, stack};

use crate::names;

const ASCENDANT: &str = names::SERRA_ASCENDANT;
const AVACYN: &str = names::AVACYN_ANGEL_OF_HOPE;
const BEARS: &str = names::GRIZZLY_BEARS;
const GIANT: &str = names::HILL_GIANT;
const BOLT: &str = names::LIGHTNING_BOLT;
const SPIKE: &str = names::LAVA_SPIKE;
const CONTROL_MAGIC: &str = names::CONTROL_MAGIC;
const JACE: &str = names::JACE_BELEREN;
const ELSPETH: &str = names::ELSPETH_KNIGHT_ERRANT;
const GARRUK: &str = names::GARRUK_WILDSPEAKER;
const IDENTITY: &str = names::FRACTURED_IDENTITY;
const RAISE: &str = names::RAISE_THE_ALARM;
const RING: &str = names::SOL_RING;
const SPLIT: &str = names::WARRANT_WARDEN;
const MOUNTAIN: &str = names::MOUNTAIN;
const SWAMP: &str = names::SWAMP;
const ISLAND: &str = names::ISLAND;
const PLAINS: &str = names::PLAINS;
const FOREST: &str = names::FOREST;

/// "Each creature deals damage to itself equal to its power."
const TO_THEMSELVES: &[Scenario] = &[
    // Each Ascendant is 1/1 as the damage is dealt. The life that brings its player to 30 makes
    // both 6/6 before state-based actions see their 1 damage.
    Scenario::new("life gained from one creature's lifelink does not change another's damage")
        .interaction(&[ASCENDANT])
        .life(P0, 29)
        .battlefield(
            P0,
            &[ASCENDANT, ASCENDANT, MOUNTAIN, MOUNTAIN, PLAINS, PLAINS],
        )
        .hand(P0, &[names::SOLAR_BLAZE])
        .actions(&[
            ME.casts(names::SOLAR_BLAZE),
            Resolve,
            ME.life(31),
            ME.controls(ASCENDANT, 2),
            ME.pt(ASCENDANT, 6, 6),
        ]),
    Scenario::new("every player's creatures deal damage to themselves and no other")
        .interaction(&[AVACYN, names::WALL_OF_OMENS])
        .battlefield(P0, &[BEARS, MOUNTAIN, MOUNTAIN, PLAINS, PLAINS])
        .battlefield(P1, &[AVACYN, names::WALL_OF_OMENS])
        .hand(P0, &[names::SOLAR_BLAZE])
        .actions(&[
            ME.casts(names::SOLAR_BLAZE),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
            THEM.controls(AVACYN, 1),
            THEM.controls(names::WALL_OF_OMENS, 1),
            ME.life(20),
            THEM.life(20),
        ]),
];

const FINALE: &str = names::FINALE_OF_PROMISE;

/// Casts the Finale for `x` with an instant and a sorcery as its targets.
const fn promised(x: u8) -> [Action; 5] {
    [
        ME.casts(FINALE),
        ME.x(x),
        ME.target_count(1),
        ME.target_count(1),
        Resolve,
    ]
}
const SMALL: [Action; 5] = promised(1);
const LARGE: [Action; 5] = promised(10);
const TWICE: [Action; 5] = promised(7);

/// "You may cast up to one target instant card and/or up to one target sorcery card from your
/// graveyard ... If X is 10 or more, copy each of those spells twice."
const ORDERED_COPIES: &[Scenario] = &[
    Scenario::new("the Finale casts an instant and a sorcery, which are exiled")
        .interaction(&[BOLT, SPIKE])
        .battlefield(P0, &[MOUNTAIN; 3])
        .graveyard(P0, &[BOLT, SPIKE])
        .hand(P0, &[FINALE])
        .actions(&[
            SMALL[0],
            SMALL[1],
            SMALL[2],
            SMALL[3],
            SMALL[4],
            ME.chooses(DecisionKind::CastOffer, SPIKE),
            ME.targets_player(THEM),
            ME.chooses(DecisionKind::CastOffer, BOLT),
            ME.targets_player(THEM),
            stack(2),
            Resolve,
            Resolve,
            THEM.life(14),
            ME.has(Zone::Exile, BOLT, 1),
            ME.has(Zone::Exile, SPIKE, 1),
            ME.has(Zone::Graveyard, FINALE, 1),
        ]),
    Scenario::new("the copies of two spells go on the stack in the order their player chooses")
        .interaction(&[BOLT, SPIKE])
        .battlefield(P0, &[MOUNTAIN; 12])
        .graveyard(P0, &[BOLT, SPIKE])
        .hand(P0, &[FINALE])
        // An instant to cast has the opponent asked for priority before each copy resolves.
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            LARGE[0],
            LARGE[1],
            LARGE[2],
            LARGE[3],
            LARGE[4],
            ME.chooses(DecisionKind::CastOffer, BOLT),
            ME.targets_player(THEM),
            ME.chooses(DecisionKind::CastOffer, SPIKE),
            ME.targets_player(THEM),
            ME.picks(SPIKE),
            ME.targets_player(THEM),
            ME.picks(BOLT),
            ME.targets_player(ME),
            ME.picks(SPIKE),
            ME.targets_player(THEM),
            // The last copy, of the one spell left, asks no order.
            ME.targets_player(ME),
            stack(6),
            Resolve,
            ME.life(17),
            THEM.life(20),
            Resolve,
            THEM.life(17),
            Resolve,
            ME.life(14),
            Resolve,
            THEM.life(14),
        ]),
    Scenario::new("a split card targeted as an instant and as a sorcery is cast once")
        .interaction(&[SPLIT])
        .battlefield(P0, &[MOUNTAIN; 9])
        .graveyard(P0, &[SPLIT])
        .hand(P0, &[FINALE])
        .actions(&[
            TWICE[0],
            TWICE[1],
            TWICE[2],
            TWICE[3],
            TWICE[4],
            ME.answers(
                DecisionKind::CastOffer,
                Pick::Cast {
                    card: SPLIT,
                    face: FaceIx::BACK,
                    costs: vellum_card::Castings::NONE,
                },
            ),
            Resolve,
            ME.controls("Sphinx Token", 1),
            ME.has(Zone::Exile, SPLIT, 1),
        ]),
];

const STORM: &str = names::STORM_THE_CITADEL;

/// "Whenever this creature deals combat damage to a player or planeswalker, destroy target artifact
/// or enchantment defending player controls."
const DEFENDER_OF_DAMAGE: &[Scenario] =
    &[
        Scenario::new("damage to a planeswalker finds the player whose planeswalker was attacked")
            .interaction(&[JACE, RING])
            .battlefield(P0, &[BEARS, RING, FOREST, FOREST, FOREST, FOREST, FOREST])
            .battlefield(P1, &[JACE, RING])
            .hand(P0, &[STORM])
            .actions(&[
                ME.casts(STORM),
                Resolve,
                ME.pt(BEARS, 4, 4),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BEARS),
                ME.chooses(DecisionKind::AttackTarget, JACE),
                advance_to(1, TurnStep::CombatDamage),
                stack(1),
                Resolve,
                THEM.has(Zone::Graveyard, JACE, 1),
                THEM.has(Zone::Graveyard, RING, 1),
                ME.controls(RING, 1),
            ]),
    ];

const OATH: &str = names::OATH_OF_KAYA;

/// "Whenever an opponent attacks a planeswalker you control with one or more creatures, Oath of
/// Kaya deals 2 damage to that player and you gain 2 life." Two planeswalkers attacked at once are
/// in the crate's `each_planeswalker` tests, since both oracles trigger it once for them.
const EACH_PLANESWALKER: &[Scenario] = &[
    Scenario::new("two creatures that attack one planeswalker trigger the Oath once")
        .interaction(&[JACE, GIANT])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[OATH, JACE])
        .battlefield(P1, &[BEARS, GIANT])
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(BEARS),
            THEM.chooses(DecisionKind::AttackTarget, JACE),
            THEM.attacks_with(GIANT),
            THEM.chooses(DecisionKind::AttackTarget, JACE),
            advance_to(2, TurnStep::DeclareAttackers),
            stack(1),
            Resolve,
            THEM.life(18),
            ME.life(22),
        ]),
    Scenario::new("an attack on the player does not trigger the Oath")
        .interaction(&[JACE])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[OATH, JACE])
        .battlefield(P1, &[BEARS])
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(BEARS),
            THEM.answers(DecisionKind::AttackTarget, Pick::DefendingPlayer),
            advance_to(2, TurnStep::PostcombatMain),
            THEM.life(20),
            ME.life(18),
        ]),
];

const DOVIN: &str = names::DOVIN_HAND_OF_CONTROL;

/// "Until your next turn, prevent all damage that would be dealt to and dealt by target permanent
/// an opponent controls."
const UNTIL_YOUR_NEXT_TURN: &[Scenario] = &[
    Scenario::new("damage to and by the permanent is prevented through the opponent's turn alone")
        .interaction(&[BOLT])
        .battlefield(P0, &[DOVIN, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[BOLT, BOLT])
        .library(P0, &[ISLAND; 3])
        .library(P1, &[ISLAND; 3])
        .actions(&[
            ME.activates(DOVIN, 1),
            Resolve,
            ME.has_loyalty(DOVIN, 4),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            ME.passes(),
            THEM.attacks_with(BEARS),
            THEM.answers(DecisionKind::AttackTarget, Pick::DefendingPlayer),
            advance_to(2, TurnStep::PostcombatMain),
            ME.life(20),
            THEM.passes(),
            ME.casts(BOLT),
            ME.targets(BEARS),
            Resolve,
            THEM.controls(BEARS, 1),
            advance_to(3, TurnStep::PrecombatMain),
            ME.casts(BOLT),
            ME.targets(BEARS),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
        ]),
    Scenario::new("the prevention stays on the permanent once its controller changes")
        .interaction(&[BOLT, CONTROL_MAGIC])
        .battlefield(P0, &[DOVIN, ISLAND, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[CONTROL_MAGIC])
        .hand(P1, &[BOLT, BOLT])
        .library(P0, &[ISLAND; 3])
        .library(P1, &[ISLAND; 3])
        .actions(&[
            ME.activates(DOVIN, 1),
            ME.targets(BEARS),
            Resolve,
            ME.casts(CONTROL_MAGIC),
            Resolve,
            ME.controls(BEARS, 1),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(BOLT),
            THEM.targets(BEARS),
            Resolve,
            ME.controls(BEARS, 1),
            advance_to(3, TurnStep::PrecombatMain),
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets(BEARS),
            THEM.has(Zone::Graveyard, BEARS, 1),
        ]),
];

const ELDERSPELL: &str = names::THE_ELDERSPELL;

/// "Put two loyalty counters on it for each planeswalker destroyed this way."
const DESTROYED_THIS_WAY: &[Scenario] = &[
    // Fractured Identity gives its caster a token copy of the Jace it exiles.
    Scenario::new("a destroyed token counts and an indestructible planeswalker does not")
        .interaction(&[JACE, ELSPETH, GARRUK, AVACYN, IDENTITY])
        .battlefield(
            P0,
            &[
                ELSPETH, SWAMP, SWAMP, PLAINS, PLAINS, PLAINS, PLAINS, ISLAND,
            ],
        )
        .battlefield(P1, &[AVACYN, GARRUK, JACE])
        .hand(P0, &[IDENTITY, ELDERSPELL])
        .actions(&[
            ME.casts(IDENTITY),
            ME.targets(JACE),
            Resolve,
            ME.controls(JACE, 1),
            ME.casts(ELDERSPELL),
            ME.target_count(2),
            ME.targets(JACE),
            ME.targets(GARRUK),
            Resolve,
            ME.controls(JACE, 0),
            THEM.controls(GARRUK, 1),
            ME.has_loyalty(ELSPETH, 6),
        ]),
];

const PRICE: &str = names::PRICE_OF_BETRAYAL;
const SEVEN_POISON: &[Counters] = &[Counters {
    kind: CounterKind::Poison,
    count: 7,
}];

/// "Remove up to five counters from target artifact, creature, planeswalker, or opponent."
const FIVE_FROM_EITHER: &[Scenario] = &[
    Scenario::new("five of an opponent's seven poison counters are removed")
        .battlefield(P0, &[SWAMP])
        .player_counters(P1, SEVEN_POISON)
        .hand(P0, &[PRICE])
        .actions(&[
            ME.casts(PRICE),
            Resolve,
            ME.removes_counter(CounterKind::Poison),
            ME.removes_counter(CounterKind::Poison),
            ME.removes_counter(CounterKind::Poison),
            ME.removes_counter(CounterKind::Poison),
            ME.removes_counter(CounterKind::Poison),
            THEM.player_counters(CounterKind::Poison, 2),
        ]),
    Scenario::new("counters are removed from a token until their player stops")
        .interaction(&[RAISE])
        .battlefield(P0, &[SWAMP])
        .permanents(
            P1,
            &[Permanent::token("Soldier Token").counters(CounterKind::PlusOne, 3)],
        )
        .graveyard(P1, &[RAISE])
        .hand(P0, &[PRICE])
        .actions(&[
            ME.casts(PRICE),
            ME.targets("Soldier Token"),
            Resolve,
            ME.removes_counter(CounterKind::PlusOne),
            ME.removes_counter(CounterKind::PlusOne),
            ME.stops_removing(),
            THEM.token_pt("Soldier Token", 2, 2),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (names::SOLAR_BLAZE, TO_THEMSELVES),
    (FINALE, ORDERED_COPIES),
    (STORM, DEFENDER_OF_DAMAGE),
    (OATH, EACH_PLANESWALKER),
    (DOVIN, UNTIL_YOUR_NEXT_TURN),
    (ELDERSPELL, DESTROYED_THIS_WAY),
    (PRICE, FIVE_FROM_EITHER),
];
