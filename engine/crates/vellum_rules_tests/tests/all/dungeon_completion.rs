//! What reads a dungeon being completed (CR 309.7) and changes how a player ventures: "whenever
//! you complete a dungeon" (`Act::CompletesDungeon`), an amount for each differently named dungeon
//! completed (`Amount::CompletedDungeonsDistinct`), room abilities that trigger an additional time
//! (`TriggerSources::DungeonRoomsYouOwn`) and a limit on the ventures of a turn
//! (`Governed::VentureCap`).
//!
//! The two test dungeons have one room each, so each venture enters one and completes it once the
//! room's ability has left the stack. The room of "Quiet Dungeon" gains its owner 1 life. That of
//! "Deadly Dungeon" also gives each creature -5/-5 until end of turn, so that creatures go to the
//! graveyard in the same check of state-based actions that completes the dungeon.

use vellum_card::effect::build::{
    creature, gain_life, modify, permanents, return_to_hand, sequence, this, venture, you,
};
use vellum_card::{
    Amount, Duration, Governed, LayerSpec, Modification, Players, PtSigns, Room, RuleChange,
    TriggerCause, TriggerSources, When, ZoneSet,
};

use super::LAND;
use super::cast::{BEAR, Game, cast};
use crate::facade::card::{Ability, CardDef, Face, Purpose, Trigger, Types};
use crate::facade::decision::Opt;
use crate::facade::ids::Seat;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, Decklist, Profile};

static QUIET: CardDef = vellum_card::definition::card(
    "Quiet Dungeon",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::DUNGEON)
        .abilities(
            &[Ability::room(&Trigger::room(&Room::new("Quiet Room", &[])))
                .effect(&gain_life(you(), 1))],
        )],
);
static DEADLY: CardDef = vellum_card::definition::card(
    "Deadly Dungeon",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::DUNGEON)
        .abilities(&[
            Ability::room(&Trigger::room(&Room::new("Deadly Room", &[]))).effect(&sequence(&[
                gain_life(you(), 1),
                modify(
                    permanents(creature()),
                    &[Modification::ModifyPt(-5, -5)],
                    Duration::EndOfTurn,
                ),
            ])),
        ])],
);

/// "Venture into the dungeon", for no mana.
static VENTURE: CardDef = vellum_card::definition::card(
    "Test Venture",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&venture(you()))])],
)
.creating(&[&QUIET, &DEADLY]);

const CREATURE: Face = Face {
    types: Types::CREATURE,
    power: Some(2),
    toughness: Some(2),
    has_mana_cost: true,
    ..Face::EMPTY
};

/// "Whenever you complete a dungeon, you gain 10 life."
static VARIS: CardDef = vellum_card::definition::card(
    "Test Varis",
    &[CREATURE.abilities(&[
        Ability::triggered(&Trigger::completes_dungeon(Players::You)).effect(&gain_life(you(), 10)),
    ])],
);

/// "Whenever you complete a dungeon, return this card from your graveyard to your hand."
static CRAWLER: CardDef = vellum_card::definition::card(
    "Test Crawler",
    &[CREATURE.abilities(&[
        Ability::triggered(&Trigger::completes_dungeon(Players::You))
            .in_zones(ZoneSet::GRAVEYARD)
            .effect(&return_to_hand(this())),
    ])],
);

/// "Room abilities of dungeons you own trigger an additional time."
static HAMA: CardDef = vellum_card::definition::card(
    "Test Hama",
    &[CREATURE.abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::TriggersAgain {
            sources: TriggerSources::DungeonRoomsYouOwn,
            cause: TriggerCause::Any,
            spells: false,
            another: false,
        },
        when: When::AsUsual,
    })])],
);

/// "Each opponent can't venture into the dungeon more than once each turn."
static SENTRY: CardDef = vellum_card::definition::card(
    "Test Sentry",
    &[CREATURE.abilities(&[Ability::rule_change(&RuleChange {
        players: Players::EachOpponent,
        what: Governed::VentureCap(1),
        when: When::Never,
    })])],
);

static TWO_FOR_EACH: Amount = Amount::Times(2, &Amount::CompletedDungeonsDistinct(Players::You));

/// "Creatures you control get +2/+2 for each differently named dungeon you've completed."
static ANTHEM: CardDef = vellum_card::definition::card(
    "Test Anthem",
    &[Face {
        types: Types::ENCHANTMENT,
        has_mana_cost: true,
        ..Face::EMPTY
    }
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(vellum_card::phrases::creature_you_control()),
        condition: None,
        modifications: &[Modification::ModifyPtBy {
            power: &TWO_FOR_EACH,
            toughness: &TWO_FOR_EACH,
            signs: PtSigns::Plus,
        }],
    })])],
);

/// "You gain 1 life for each differently named dungeon you've completed."
static REWARD: CardDef = vellum_card::definition::card(
    "Test Reward",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&vellum_card::Effect::GainLife {
            player: you(),
            amount: Amount::CompletedDungeonsDistinct(Players::You),
        })])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &BEAR, &VENTURE, &VARIS, &CRAWLER, &HAMA, &SENTRY, &ANTHEM, &REWARD,
]);
const DECK: &Decklist = &[
    (30, LAND.name),
    (4, BEAR.name),
    (10, VENTURE.name),
    (4, VARIS.name),
    (2, CRAWLER.name),
    (2, HAMA.name),
    (2, SENTRY.name),
    (2, ANTHEM.name),
    (4, REWARD.name),
];

/// A game of test decks, each player holding a land they never play.
fn game() -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    for player in [g.me, g.them] {
        g.give(player, LAND.name, Zone::Hand);
    }
    g
}

/// `player`'s life total.
fn life(g: &Game, player: Seat) -> i16 {
    g.s.player(player).life()
}

/// `player` casts `card` in their own main phase, and it and what it triggers resolve, with a venture
/// entering `dungeon`.
fn resolve(g: &mut Game, player: Seat, card: &CardDef, dungeon: &CardDef) {
    g.main(player);
    let number = g.t.dungeon_named(dungeon.name).unwrap();
    let slot = g.give(player, card.name, Zone::Hand);
    g.pick(cast(slot));
    while !g.s.stack().is_empty() || !g.s.triggers().is_empty() {
        let d = g.decide();
        if d.prompt.purpose == Purpose::Dungeon {
            g.pick(Opt::Number(number));
        } else {
            g.choose(Choice(0));
        }
    }
}

/// How many dungeons `player` has completed.
fn completed(g: &Game, player: Seat) -> u8 {
    g.s.dungeon_place(player).completed()
}

#[test]
fn completing_a_dungeon_triggers_for_its_owner_alone_each_time() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let _ = g.give(me, VARIS.name, Zone::Battlefield);
    let (mine, theirs) = (life(&g, me), life(&g, them));
    resolve(&mut g, me, &VENTURE, &QUIET);
    assert_eq!(completed(&g, me), 1);
    assert_eq!(life(&g, me), mine + 11);
    // The same dungeon again is completed again.
    resolve(&mut g, me, &VENTURE, &QUIET);
    assert_eq!(life(&g, me), mine + 22);
    resolve(&mut g, them, &VENTURE, &QUIET);
    assert_eq!(completed(&g, them), 1);
    assert_eq!(life(&g, me), mine + 22);
    assert_eq!(life(&g, them), theirs + 1);
}

/// State-based actions are performed at once, so a permanent that dies in the check that completes
/// the dungeon is gone as the game looks for abilities that trigger, and a card that died in it is in
/// the graveyard.
#[test]
fn a_completion_is_heard_from_where_cards_are_after_the_same_state_based_actions() {
    let mut g = game();
    let me = g.me;
    let varis = g.give(me, VARIS.name, Zone::Battlefield);
    let crawler = g.give(me, CRAWLER.name, Zone::Battlefield);
    let before = life(&g, me);
    resolve(&mut g, me, &VENTURE, &DEADLY);
    assert_eq!(completed(&g, me), 1);
    assert_eq!(life(&g, me), before + 1, "a dead permanent hears nothing");
    assert_eq!(g.s.object(varis).zone(), Zone::Graveyard);
    assert_eq!(g.s.object(crawler).zone(), Zone::Hand);
}

#[test]
fn a_card_that_hears_from_the_graveyard_does_not_from_the_battlefield() {
    let mut g = game();
    let me = g.me;
    let crawler = g.give(me, CRAWLER.name, Zone::Battlefield);
    let buried = g.give(me, CRAWLER.name, Zone::Graveyard);
    resolve(&mut g, me, &VENTURE, &QUIET);
    assert_eq!(g.s.object(crawler).zone(), Zone::Battlefield);
    assert_eq!(g.s.object(buried).zone(), Zone::Hand);
}

#[test]
fn a_room_ability_triggers_once_more_for_each_effect_of_its_owner() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let _ = g.give(me, HAMA.name, Zone::Battlefield);
    let (mine, theirs) = (life(&g, me), life(&g, them));
    resolve(&mut g, me, &VENTURE, &QUIET);
    assert_eq!(life(&g, me), mine + 2);
    assert_eq!(completed(&g, me), 1, "the marker moves once");
    let _ = g.give(me, HAMA.name, Zone::Battlefield);
    resolve(&mut g, me, &VENTURE, &QUIET);
    assert_eq!(life(&g, me), mine + 5);
    resolve(&mut g, them, &VENTURE, &QUIET);
    assert_eq!(life(&g, them), theirs + 1);
}

#[test]
fn a_permanent_that_changes_control_doubles_only_its_new_controllers_rooms() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let hama = g.give(me, HAMA.name, Zone::Battlefield);
    g.s.board().set_controller(hama, them);
    let (mine, theirs) = (life(&g, me), life(&g, them));
    resolve(&mut g, me, &VENTURE, &QUIET);
    assert_eq!(life(&g, me), mine + 1);
    resolve(&mut g, them, &VENTURE, &QUIET);
    assert_eq!(life(&g, them), theirs + 2);
}

#[test]
fn a_limit_stops_an_opponents_second_venture_of_the_turn() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    // The limit's own controller ventures as often as they like.
    let _ = g.give(them, SENTRY.name, Zone::Battlefield);
    resolve(&mut g, them, &VENTURE, &QUIET);
    resolve(&mut g, them, &VENTURE, &QUIET);
    assert_eq!(completed(&g, them), 2);

    let before = life(&g, me);
    resolve(&mut g, me, &VENTURE, &QUIET);
    resolve(&mut g, me, &VENTURE, &QUIET);
    assert_eq!(completed(&g, me), 1);
    assert_eq!(life(&g, me), before + 1);
    // The count begins again with the next turn.
    let turn = g.s.turn().number();
    while g.s.turn().number() == turn {
        g.decide();
        g.choose(Choice(0));
    }
    resolve(&mut g, me, &VENTURE, &QUIET);
    assert_eq!(completed(&g, me), 2);
}

#[test]
fn a_limit_counts_the_venture_made_before_it_began() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    resolve(&mut g, me, &VENTURE, &QUIET);
    let _ = g.give(them, SENTRY.name, Zone::Battlefield);
    resolve(&mut g, me, &VENTURE, &QUIET);
    assert_eq!(completed(&g, me), 1);
}

#[test]
fn dungeons_count_by_name_however_often_and_whenever_completed() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let before = life(&g, me);
    resolve(&mut g, me, &REWARD, &QUIET);
    assert_eq!(life(&g, me), before);
    resolve(&mut g, me, &VENTURE, &QUIET);
    resolve(&mut g, me, &VENTURE, &QUIET);
    // Completed before the ability that counts them was there.
    let _ = g.give(me, ANTHEM.name, Zone::Battlefield);
    let bear = g.give(me, BEAR.name, Zone::Battlefield);
    g.main(me);
    g.decide();
    let power = |g: &Game| g.s.derived(bear).power;
    assert_eq!(power(&g), 4);
    resolve(&mut g, them, &VENTURE, &QUIET);
    g.main(me);
    g.decide();
    assert_eq!(power(&g), 4, "an opponent's dungeon is not yours");
    let before = life(&g, me);
    resolve(&mut g, me, &REWARD, &QUIET);
    assert_eq!(life(&g, me), before + 1);
    // The room gives the 4/4 Bear -5/-5, which kills it before the second name is counted.
    resolve(&mut g, me, &VENTURE, &DEADLY);
    assert_eq!(g.s.object(bear).zone(), Zone::Graveyard);
    let next = g.give(me, BEAR.name, Zone::Battlefield);
    g.main(me);
    g.decide();
    assert_eq!(g.s.derived(next).power, 6);
    let before = life(&g, me);
    resolve(&mut g, me, &REWARD, &QUIET);
    assert_eq!(life(&g, me), before + 2);
}
