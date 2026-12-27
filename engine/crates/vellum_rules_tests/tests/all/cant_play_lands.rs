//! "Target player can't play lands this turn if {R} was spent to cast this spell and can't cast
//! creature spells this turn if {W} was spent to cast this spell." (see CR 101.2, CR 305.2b,
//! CR 611.2), with test-only cards.

use vellum_card::prelude::*;

use super::cast::{Game, cast, index_of};
use super::events::resolve_all;
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, Decklist, Opt, Profile, land_plays_left};

const fn ban(what: Governed) -> RuleChange {
    RuleChange {
        players: target_player(),
        what,
        when: When::Never,
    }
}

static HOLD: CardDef = card(
    "Test Hold",
    &[Face::EMPTY
        .cost(mana("{2}"))
        .types(Types::INSTANT)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                if_then(
                    Condition::SpentMana(mana("{R}")),
                    &change_rule(&const { ban(Governed::PlayLands) }, Duration::EndOfTurn),
                ),
                if_then(
                    Condition::SpentMana(mana("{W}")),
                    &change_rule(
                        &const { ban(Governed::CastSpells(creature())) },
                        Duration::EndOfTurn,
                    ),
                ),
            ]))])],
);
static RED: CardDef = card(
    "Test Red Land",
    &[Face::EMPTY
        .types(Types::LAND)
        .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Red))])],
);
static WHITE: CardDef = card(
    "Test White Land",
    &[Face::EMPTY
        .types(Types::LAND)
        .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::White))])],
);
static BLUE: CardDef = card(
    "Test Blue Land",
    &[Face::EMPTY
        .types(Types::LAND)
        .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Blue))])],
);
/// A land with "{T}: You gain 1 life."
static SPRING: CardDef = card(
    "Test Spring",
    &[Face::EMPTY
        .types(Types::LAND)
        .abilities(&[Ability::activated(Cost::TAP).effect(&gain_life(you(), 1))])],
);
static BEAR: CardDef = card(
    "Test Bear",
    &[Face {
        has_mana_cost: true,
        ..Face::EMPTY.cost(ManaCost::NONE)
    }
    .types(Types::CREATURE)
    .power_toughness(2, 2)],
);
/// "You may play an additional land on each of your turns."
static EXPLORER: CardDef = card(
    "Test Explorer",
    &[Face {
        has_mana_cost: true,
        ..Face::EMPTY.cost(ManaCost::NONE)
    }
    .types(Types::ENCHANTMENT)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::ExtraLandPlays(1),
        when: When::AsUsual,
    })])],
);

/// To hold: a player with nothing to do passes silently, and the turn would go on.
static INSTANT: CardDef = card(
    "Test Instant",
    &[Face {
        has_mana_cost: true,
        ..Face::EMPTY.cost(ManaCost::NONE)
    }
    .types(Types::INSTANT)
    .abilities(&[Ability::spell().effect(&gain_life(you(), 1))])],
);

static CARDS: CardTable = CardTable::new(&[
    &HOLD, &INSTANT, &RED, &WHITE, &BLUE, &SPRING, &BEAR, &EXPLORER,
]);
const DECK: &Decklist = &[
    (2, HOLD.name),
    (2, INSTANT.name),
    (10, RED.name),
    (10, WHITE.name),
    (10, BLUE.name),
    (4, SPRING.name),
    (4, BEAR.name),
    (2, EXPLORER.name),
];

fn plays_land(g: &mut Game, land: Slot) -> bool {
    let d = g.current();
    index_of(&d, Opt::PlayLand(land)).is_some()
}

/// I cast the spell with the mana of `lands` at the opponent, whose turn it is, and the opponent's
/// land and creature card are returned.
fn held(lands: [&CardDef; 2]) -> (Game, Slot, Slot) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    for land in lands {
        g.give(me, land.name, Zone::Battlefield);
    }
    let hold = g.give(me, HOLD.name, Zone::Hand);
    let land = g.give(them, SPRING.name, Zone::Hand);
    let bear = g.give(them, BEAR.name, Zone::Hand);
    g.give(them, INSTANT.name, Zone::Hand);
    g.main(them);
    g.s.board().set_priority(me);
    g.pick(cast(hold));
    g.pick(Opt::Player(them));
    resolve_all(&g.t, &mut g.s, &mut g.x);
    g.main(them);
    (g, land, bear)
}

#[test]
fn the_mana_spent_says_which_bans_apply() {
    for (lands, no_lands, no_creatures) in [
        ([&RED, &BLUE], true, false),
        ([&WHITE, &BLUE], false, true),
        ([&RED, &WHITE], true, true),
        ([&BLUE, &BLUE], false, false),
    ] {
        let (mut g, land, bear) = held(lands);
        let names = lands.map(|land| land.name);
        assert_eq!(plays_land(&mut g, land), !no_lands, "{names:?}");
        assert_eq!(g.offers_cast(bear), !no_creatures, "{names:?}");
        assert_eq!(land_plays_left(&g.s, &g.t, g.me), 1, "only the target");
    }
}

/// See CR 101.2: "the "can't" effect takes precedence", over a land play that an effect adds later
/// too. The lands already there keep their abilities.
#[test]
fn a_later_extra_land_play_is_stopped_and_lands_still_work() {
    let (mut g, land, _) = held([&RED, &BLUE]);
    let them = g.them;
    let spring = g.give(them, SPRING.name, Zone::Battlefield);
    g.give(them, EXPLORER.name, Zone::Battlefield);
    assert!(!plays_land(&mut g, land));
    let life = g.s.player(them).life();
    g.pick(Opt::Activate {
        slot: spring,
        ability: crate::facade::card::ObjectAbility::own(0),
    });
    resolve_all(&g.t, &mut g.s, &mut g.x);
    assert_eq!(g.s.player(them).life(), life + 1);
}

#[test]
fn the_ban_ends_with_the_turn() {
    let (mut g, land, _) = held([&RED, &WHITE]);
    let (them, turn) = (g.them, g.s.turn().number());
    assert_eq!(land_plays_left(&g.s, &g.t, them), 0);
    while g.s.turn().number() < turn + 2 {
        g.decide();
        g.choose(Choice(0));
    }
    g.main(them);
    assert!(plays_land(&mut g, land));
}
