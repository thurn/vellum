//! "Damage that would reduce your life total to less than 1 reduces it to 1 instead", of a permanent
//! and of an emblem, read of all the life that the damage dealt at one time has the player lose and
//! gain ([CR 120.4c]): "damage that's been dealt is processed into its results, as modified by
//! replacement effects that interact with those results".
//!
//! [CR 120.4c]: https://yawgatog.com/resources/magic-rules/#R1204c

use vellum_card::effect::build::{
    damage_from, get_emblem, permanents, prevent_next_combat_damage_to_players, replace_until, you,
};
use vellum_card::phrases::creature_you_control;
use vellum_card::prelude::{
    Ability, Amount, CardDef, Cost, Duration, Effect, Face, Filter, Keywords, Players, TargetSpec,
    Trigger, Types, card, exists, lose_life, target,
};
use vellum_card::{Recipients, Replaced, Replacement, Rewrite};

use super::LAND;
use super::cast::{Game, cast};
use super::countdowns::next_turn;
use super::events::resolve_all;
use crate::facade::card::{ManaCost, ObjectAbility};
use crate::facade::ids::{Seat, Slot};
use crate::facade::replacement::event::Recipient;
use crate::facade::state::Zone;
use crate::facade::table::Capability;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile, TurnStep};

const fn creature(power: i8, toughness: i8) -> Face {
    Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(power, toughness)
}

const fn sorcery(abilities: &'static [Ability]) -> Face {
    Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(abilities)
}

const fn enchantment(abilities: &'static [Ability]) -> Face {
    Face::EMPTY.types(Types::ENCHANTMENT).abilities(abilities)
}

/// "If you control a creature, damage that would reduce your life total to less than 1 reduces it
/// to 1 instead."
const FLOOR: &[Ability] = &[Ability::replacing(&Replacement::damage_life_floor(1))
    .only_if(&exists(&permanents(creature_you_control())))];

static SHRINE: CardDef = card("Test Shrine", &[enchantment(FLOOR)]);
/// "Damage that would reduce your life total to less than 7 reduces it to 7 instead."
static HIGH_SHRINE: CardDef = card(
    "Test High Shrine",
    &[enchantment(&[Ability::replacing(
        &Replacement::damage_life_floor(7),
    )])],
);
static EMBLEM: CardDef = card("Test Floor Emblem", &[Face::EMPTY.abilities(FLOOR)]);
/// "When this enchantment enters, you get" the emblem.
static GIVER: CardDef = card(
    "Test Giver",
    &[enchantment(&[
        Ability::triggered(&Trigger::ENTERS).effect(&get_emblem(you(), &EMBLEM))
    ])],
)
.creating(&[&EMBLEM]);
static WALL: CardDef = card("Test Wall", &[creature(0, 9)]);
static OGRE: CardDef = card("Test Ogre", &[creature(5, 5)]);
static VAMPIRE: CardDef = card(
    "Test Vampire",
    &[creature(3, 3).keywords(Keywords::LIFELINK)],
);
static INFECTOR: CardDef = card(
    "Test Infector",
    &[creature(5, 5).keywords(Keywords::INFECT)],
);
/// "Each creature deals 3 damage to each player."
static VOLLEY: CardDef = card(
    "Test Volley",
    &[sorcery(&[Ability::spell().effect(&damage_from(
        permanents(Filter::Types(Types::CREATURE)),
        &Recipients::Players(Players::EachPlayer),
        Amount::Fixed(3),
    ))])],
);
/// "Each player loses 3 life."
static DRAIN: CardDef = card(
    "Test Drain",
    &[sorcery(&[
        Ability::spell().effect(&lose_life(Players::EachPlayer, 3))
    ])],
);
/// "If you would gain life, you gain twice that much life instead."
static REFLECTION: CardDef = card(
    "Test Reflection",
    &[enchantment(&[Ability::replacing(
        &Replacement::multiplies_life_gained(Players::You, 2),
    )])],
);
/// "If you would gain life, you gain that much life plus 1 instead."
static BONUS: CardDef = card(
    "Test Bonus",
    &[enchantment(&[Ability::replacing(
        &Replacement::plus_life_gained(Players::You, 1),
    )])],
);
/// "If your life total would be reduced to 0 or less, instead transform this enchantment and your
/// life total becomes 3. Then if it didn't transform this way, you lose the game." It has one face.
static LAST_STAND: CardDef = card(
    "Test Last Stand",
    &[enchantment(&[Ability::replacing(&Replacement {
        replaces: Replaced::LifeReducedToZeroOrLess,
        rewrite: Rewrite::TransformAndSetLifeOrLose(3),
    })])],
);
/// "If you would lose life, you lose twice that much life instead."
static WOUND: CardDef = card(
    "Test Wound",
    &[enchantment(&[Ability::replacing(
        &Replacement::multiplies_life_lost(Players::You, 2),
    )])],
);
/// "{0}: The next time target creature would deal combat damage to one or more players this
/// combat, prevent that damage. If damage is prevented this way, you gain that much life."
static STRIKE: CardDef = card(
    "Test Strike",
    &[enchantment(&[
        Ability::activated(Cost::NONE)
            .target(&TargetSpec::creature())
            .effect(&prevent_next_combat_damage_to_players(target(), 1)),
        Ability::replacing(&Replacement::IF_PREVENTED).effect(&Effect::GainLife {
            player: Players::You,
            amount: Amount::Carried,
        }),
    ])],
);

/// "Until end of turn, damage that would reduce your life total to less than 1 reduces it to 1
/// instead."
static REPRIEVE: CardDef = card(
    "Test Reprieve",
    &[sorcery(&[Ability::spell().effect(&replace_until(
        &Replacement::damage_life_floor(1),
        Duration::EndOfTurn,
    ))])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &SHRINE,
    &HIGH_SHRINE,
    &GIVER,
    &WALL,
    &OGRE,
    &VAMPIRE,
    &INFECTOR,
    &VOLLEY,
    &DRAIN,
    &REFLECTION,
    &WOUND,
    &STRIKE,
    &BONUS,
    &LAST_STAND,
    &REPRIEVE,
]);
const DECK: &Decklist = &[
    (20, LAND.name),
    (2, SHRINE.name),
    (1, HIGH_SHRINE.name),
    (1, GIVER.name),
    (1, WALL.name),
    (2, OGRE.name),
    (1, VAMPIRE.name),
    (1, INFECTOR.name),
    (1, VOLLEY.name),
    (1, DRAIN.name),
    (1, REFLECTION.name),
    (1, WOUND.name),
    (1, STRIKE.name),
    (1, BONUS.name),
    (1, LAST_STAND.name),
    (1, REPRIEVE.name),
];

/// A game in which I am at `life` and control the permanents `mine`.
fn game(life: i16, mine: &[&CardDef]) -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    for def in mine {
        g.give(g.me, def.name, Zone::Battlefield);
    }
    g.s.board().set_life(g.me, life);
    g
}

fn life(g: &Game, player: Seat) -> i16 {
    g.s.player(player).life()
}

/// Has `source` deal `amount` damage to `to`, and returns how much was dealt.
fn deal(g: &mut Game, source: Slot, to: Seat, amount: u8, combat: bool) -> u8 {
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    let source = g.s.object_ref(source);
    let mut game = crate::facade::game::Game::new(&mut g.s, &g.t, &mut g.x.events);
    let to = Recipient::Player(to);
    crate::facade::combat::damage::deal(&mut game, source, to, amount, combat).unwrap()
}

/// Casts the card named `name` and lets it resolve.
fn resolve(g: &mut Game, name: &str) {
    let slot = g.give(g.me, name, Zone::Hand);
    g.pick(cast(slot));
    resolve_all(&g.t, &mut g.s, &mut g.x);
}

/// "Serra's emblem doesn't prevent damage. It only changes the result of damage dealt to you. For
/// example, a creature with lifelink that deals damage to you will still cause its controller to
/// gain life".
#[test]
fn all_the_damage_is_dealt_and_its_lifelink_gains_all_of_it() {
    let mut g = game(4, &[&SHRINE, &WALL]);
    let (me, them) = (g.me, g.them);
    let vampire = g.give(them, VAMPIRE.name, Zone::Battlefield);
    assert_eq!(deal(&mut g, vampire, me, 3, false), 3);
    assert_eq!((life(&g, me), life(&g, them)), (1, 23), "exactly to 1");
    assert_eq!(deal(&mut g, vampire, me, 9, true), 9);
    assert_eq!((life(&g, me), life(&g, them)), (1, 32));
}

#[test]
fn it_needs_a_creature_of_its_controller_and_protects_nobody_else() {
    let mut g = game(3, &[&SHRINE]);
    let (me, them) = (g.me, g.them);
    let ogre = g.give(them, OGRE.name, Zone::Battlefield);
    deal(&mut g, ogre, me, 5, false);
    assert_eq!(life(&g, me), -2, "I control no creature");
    let mut g = game(3, &[&SHRINE, &WALL]);
    let ogre = g.give(them, OGRE.name, Zone::Battlefield);
    g.s.board().set_life(them, 3);
    deal(&mut g, ogre, them, 5, false);
    assert_eq!(life(&g, them), -2);
}

/// "If you have less than 1 life and somehow haven't lost the game, damage dealt to you reduces
/// your life total further below 0 (as normal)."
#[test]
fn a_total_already_below_the_number_falls_further() {
    for (before, after) in [(0, -5), (-3, -8), (1, 1), (2, 1)] {
        let mut g = game(before, &[&SHRINE, &WALL]);
        let me = g.me;
        let ogre = g.give(g.them, OGRE.name, Zone::Battlefield);
        deal(&mut g, ogre, me, 5, false);
        assert_eq!(life(&g, me), after, "from {before}");
    }
}

/// Of two numbers the higher holds, until the total is below it.
#[test]
fn the_highest_number_that_applies_holds() {
    for (before, after) in [(9, 7), (7, 7), (6, 1)] {
        let mut g = game(before, &[&SHRINE, &HIGH_SHRINE, &WALL]);
        let me = g.me;
        let ogre = g.give(g.them, OGRE.name, Zone::Battlefield);
        deal(&mut g, ogre, me, 9, false);
        assert_eq!(life(&g, me), after, "from {before}");
    }
}

/// An emblem's ability works from the command zone (see CR 114.4), for its player alone.
#[test]
fn an_emblem_keeps_its_player_at_1() {
    let mut g = game(3, &[&WALL]);
    let (me, them) = (g.me, g.them);
    let emblem = g.t.index_named(EMBLEM.name).unwrap();
    g.s.add_emblem(me, emblem).unwrap();
    let ogre = g.give(them, OGRE.name, Zone::Battlefield);
    deal(&mut g, ogre, me, 5, false);
    assert_eq!(life(&g, me), 1);
    g.s.board().set_life(them, 3);
    deal(&mut g, ogre, them, 5, false);
    assert_eq!(life(&g, them), -2);
}

/// Three sources deal 3 damage each at once: one loss of 9, and with a creature with lifelink of
/// mine a gain of 6 in the same event.
#[test]
fn damage_dealt_at_once_is_one_loss_and_counts_the_life_gained() {
    let cases: [(&[&CardDef], i16, i16); 5] = [
        (&[&SHRINE, &OGRE, &OGRE, &WALL], 5, 1),
        // 5 - 9 + 6 is 2, which is not less than 1, so all 9 is lost.
        (&[&SHRINE, &OGRE, &OGRE, &VAMPIRE], 5, 2),
        // 2 - 9 + 6 is less than 1.
        (&[&SHRINE, &OGRE, &OGRE, &VAMPIRE], 2, 1),
        // 2 - 9 + 12 is 5.
        (&[&SHRINE, &REFLECTION, &OGRE, &OGRE, &VAMPIRE], 2, 5),
        // 5 - 18 + 6 is less than 1, and the loss is doubled before the ability applies.
        (&[&SHRINE, &WOUND, &OGRE, &OGRE, &VAMPIRE], 5, 1),
    ];
    for (mine, before, after) in cases {
        let mut g = game(before, mine);
        resolve(&mut g, VOLLEY.name);
        assert_eq!(life(&g, g.me), after, "from {before} with {}", mine[1].name);
        assert_eq!(life(&g, g.them), 11);
    }
}

#[test]
fn a_loss_that_is_no_damage_is_not_changed() {
    let mut g = game(9, &[&HIGH_SHRINE]);
    resolve(&mut g, DRAIN.name);
    assert_eq!(life(&g, g.me), 6);
}

/// Damage from a source with infect has a player lose no life (see CR 120.3b).
#[test]
fn infect_gives_its_counters_and_takes_no_life() {
    let mut g = game(3, &[&SHRINE, &WALL]);
    let me = g.me;
    let infector = g.give(g.them, INFECTOR.name, Zone::Battlefield);
    assert_eq!(deal(&mut g, infector, me, 5, false), 5);
    assert_eq!(life(&g, me), 3);
}

/// With one ability that doubles a life gain and one that adds to it, the order is mine to choose,
/// and neither order leaves me below 1: I gain 13 or 14, and lose the 14 that a gain of 13 allows.
#[test]
fn neither_order_of_two_changes_to_the_gain_leaves_too_little() {
    let mine: &[&CardDef] = &[&SHRINE, &WOUND, &REFLECTION, &BONUS, &OGRE, &OGRE, &VAMPIRE];
    let mut totals = [0, 1].map(|order| {
        let mut g = game(2, mine);
        let volley = g.give(g.me, VOLLEY.name, Zone::Hand);
        g.pick(cast(volley));
        g.pass_both();
        let mut asked = 0;
        while g.current().kind == DecisionKind::ChooseObject {
            asked += 1;
            g.choose(Choice(order));
        }
        assert_eq!(asked, 1);
        life(&g, g.me)
    });
    totals.sort_unstable();
    assert_eq!(totals, [1, 2]);
}

/// Where another ability would replace a loss of all my life and have me lose the game, this one is
/// applied first, and leaves it nothing to replace.
#[test]
fn it_applies_before_a_replacement_of_a_lethal_loss() {
    let mut g = game(2, &[&SHRINE, &LAST_STAND, &WALL]);
    let me = g.me;
    let ogre = g.give(g.them, OGRE.name, Zone::Battlefield);
    deal(&mut g, ogre, me, 5, false);
    assert_eq!(life(&g, me), 1);
    assert!(g.s.outcome().is_none());
}

/// Everything of theirs attacks me on their turn, and I block nothing. With `strike`, I use that
/// Test Strike on its attacker once it attacks.
fn attacked(g: &mut Game, strike: Option<(Slot, Slot)>) {
    let (me, them) = (g.me, g.them);
    g.main(them);
    let (mut strike, attacker) = strike.unzip();
    loop {
        let d = g.decide();
        if g.s.turn().step() == TurnStep::PostcombatMain || g.s.turn().active() == me {
            return;
        }
        let first = |wanted: &dyn Fn(Opt) -> bool| {
            (0..d.len() as u16)
                .map(Choice)
                .find(|&c| d.candidates.option(c).is_some_and(wanted))
        };
        match d.kind {
            DecisionKind::Attacker => match first(&|o| matches!(o, Opt::Attack { .. })) {
                Some(c) => g.choose(c),
                None => g.pick(Opt::Done),
            },
            DecisionKind::Blocker => g.pick(Opt::Done),
            DecisionKind::Priority
                if g.s.turn().step() == TurnStep::DeclareAttackers && d.player == me =>
            {
                match strike.take() {
                    Some(slot) => g.pick(Opt::Activate {
                        slot,
                        ability: ObjectAbility::own(0),
                    }),
                    None => g.choose(Choice(0)),
                }
            }
            DecisionKind::Target => g.pick_object(attacker.expect("an attacker")),
            _ => g.choose(Choice(0)),
        }
    }
}

/// The second example of [CR 120.4d]: at 2 life, attacked by two 5/5 creatures the damage of one of
/// which is prevented, "the defending player loses 5 life, the defending player gains 5 life", and
/// "Worship's effect is not applied". So the total stays 2, where a loss cut to 1 would leave 6.
///
/// [CR 120.4d]: https://yawgatog.com/resources/magic-rules/#R1204d
#[test]
fn life_gained_for_prevented_combat_damage_counts() {
    for (with_strike, after) in [(false, 1), (true, 2)] {
        let mut g = game(2, &[&SHRINE, &WALL]);
        let (me, them) = (g.me, g.them);
        let strike = g.give(me, STRIKE.name, Zone::Battlefield);
        let ogre = g.give(them, OGRE.name, Zone::Battlefield);
        g.give(them, OGRE.name, Zone::Battlefield);
        attacked(&mut g, with_strike.then_some((strike, ogre)));
        assert_eq!(life(&g, me), after, "with the strike: {with_strike}");
    }
}

/// A game without such a card gathers no damage and looks for no such ability.
#[test]
fn a_game_without_such_a_card_lacks_the_capability() {
    let g = game(3, &[]);
    assert!(g.t.can(Capability::DamageLifeFloor) && g.t.can(Capability::GatherDamage));
    let deck: &Decklist = &[(20, LAND.name), (2, OGRE.name)];
    let g = Game::with(&CARDS, deck, Profile::EXACT);
    assert!(!g.t.can(Capability::DamageLifeFloor) && !g.t.can(Capability::GatherDamage));
}

/// A resolved spell's floor needs no permanent: it covers its controller alone, and ends with the
/// turn.
#[test]
fn a_floor_a_spell_started_lasts_until_end_of_turn() {
    // The strike's free ability gives me a choice, so the game doesn't pass on to the next turn.
    let mut g = game(2, &[&STRIKE]);
    let (me, them) = (g.me, g.them);
    let ogre = g.give(them, OGRE.name, Zone::Battlefield);
    g.s.board().set_life(them, 8);
    resolve(&mut g, REPRIEVE.name);
    deal(&mut g, ogre, me, 5, false);
    deal(&mut g, ogre, them, 5, false);
    assert_eq!((life(&g, me), life(&g, them)), (1, 3));
    g.s.board().set_life(me, 4);
    next_turn(&mut g);
    deal(&mut g, ogre, me, 5, false);
    assert_eq!(life(&g, me), -1);
}
