//! Space sculptor and the sectors creatures are assigned to (CR 702.158, CR 704.5u).

use vellum_card::prelude::*;

use super::LAND;
use super::ability_removal::HUMBLE;
use super::cast::Game;
use super::stacks::{large_game_of, put_token_stack_on_battlefield};
use crate::facade::card::ObjectAbility;
use crate::facade::ids::Seat;
use crate::facade::profile::Limits;
use crate::facade::replacement::event::{Reason, move_one};
use crate::facade::state::RuleKind;
use crate::facade::table::Capability;
use crate::facade::{
    CardTable, Choice, DecisionKind, Decklist, Opt, Profile, Replay, Scratch, Slot, Step, apply,
    next,
};

const fn free(types: Types) -> Face {
    Face::EMPTY.cost(ManaCost::NONE).types(types)
}

static ONLY_BLOCKS_WITHIN: RuleChange = RuleChange {
    players: Players::EachPlayer,
    what: Governed::BlockSameSector,
    when: When::AsUsual,
};

/// A planeswalker with space sculptor and an ability for each thing sectors do.
static SCULPTOR: CardDef = card(
    "Test Sculptor",
    &[free(Types::PLANESWALKER)
        .loyalty(5)
        .keywords(Keywords::SPACE_SCULPTOR)
        .abilities(&[
            Ability::loyalty(1).effect(&change_rule(&ONLY_BLOCKS_WITHIN, Duration::EndOfTurn)),
            Ability::loyalty(-1).effect(&sequence(&[
                CHOOSE_SECTOR,
                add_counters(those(), CounterKind::PlusOne, 1),
            ])),
            Ability::loyalty(-5).effect(&sequence(&[CHOOSE_SECTOR, destroy(those())])),
        ])],
);
/// A creature with space sculptor, which is assigned to a sector itself.
static SHAPER: CardDef = card(
    "Test Shaper",
    &[free(Types::CREATURE)
        .power_toughness(1, 1)
        .keywords(Keywords::SPACE_SCULPTOR)],
);
static BEAR: CardDef = card("Test Bear", &[free(Types::CREATURE).power_toughness(2, 2)]);
/// "Exile target permanent, then return it to the battlefield under its owner's control."
static BLINK: CardDef = card(
    "Test Blink",
    &[free(Types::SORCERY).abilities(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
        .effect(&sequence(&[
            exile(target()),
            put_onto_battlefield(&onto_battlefield(those())),
        ]))])],
);
/// "Gain control of target creature."
static THEFT: CardDef = card(
    "Test Theft",
    &[
        free(Types::SORCERY).abilities(&[Ability::spell().target(&TargetSpec::creature()).effect(
            &modify(target(), &[Modification::Control], Duration::Indefinite),
        )]),
    ],
);
/// "Create a token that's a copy of target creature."
static TWIN: CardDef = card(
    "Test Twin",
    &[free(Types::SORCERY).abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&create_copy(you(), target()))])],
);
static TOKEN: CardDef = card(
    "Test Soldier",
    &[free(Types::CREATURE).power_toughness(1, 1)],
);
static MUSTER: CardDef = card(
    "Test Muster",
    &[
        free(Types::SORCERY).abilities(&[Ability::spell().effect(&create_tokens(
            you(),
            &TOKEN,
            1,
        ))]),
    ],
)
.creating(&[&TOKEN]);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &SCULPTOR, &SHAPER, &BEAR, &BLINK, &THEFT, &TWIN, &MUSTER, &HUMBLE, &PETRIFY,
]);
const DECK: &Decklist = &[
    (24, "Test Land"),
    (2, "Test Sculptor"),
    (2, "Test Shaper"),
    (4, "Test Bear"),
    (2, "Test Blink"),
    (2, "Test Theft"),
    (2, "Test Twin"),
    (1, "Test Muster"),
    (1, "Test Humble"),
    (1, "Test Petrify"),
];

const ALPHA: Opt = Opt::Number(0);
const BETA: Opt = Opt::Number(1);
const GAMMA: Opt = Opt::Number(2);

fn game() -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    for player in [g.me, g.them] {
        g.give(player, LAND.name, Zone::Hand);
    }
    g
}

/// Answers the question about the sector of `slot`, which `player` must be asked now.
fn assign(g: &mut Game, player: Seat, slot: Slot, sector: Opt) {
    let d = g.decide();
    assert_eq!(d.prompt.purpose, Purpose::Sector, "{d:?}");
    assert_eq!(d.player, player, "{d:?}");
    assert_eq!(d.about.sole(), Some(slot), "{d:?}");
    assert_eq!(d.len(), 3, "{d:?}");
    g.pick(sector);
}

/// No sector is asked for, and a player has priority.
fn nothing_asked(g: &mut Game) {
    let d = g.decide();
    assert_eq!(d.kind, DecisionKind::Priority, "{d:?}");
}

/// Casts the card named `name` from `me`'s hand at `aim` and lets it resolve.
fn cast(g: &mut Game, name: &str, aim: Option<Slot>) {
    let slot = g.give(g.me, name, Zone::Hand);
    g.pick(Opt::Cast {
        slot,
        face: FaceIx::FRONT,
        costs: Castings::NONE,
    });
    if let Some(aim) = aim
        && g.current().kind != DecisionKind::Priority
    {
        g.pick_object(aim);
    }
    g.pass_both();
}

/// Activates loyalty ability `ability` of the permanent in `slot`.
fn activate(g: &mut Game, slot: Slot, ability: u8) {
    let d = g.decide();
    let index = (0..d.len())
        .map(|i| Choice(i as u16))
        .find(|&c| {
            matches!(d.candidates.option(c), Some(Opt::Activate { slot: of, ability: a, .. })
                if of == slot && a == ObjectAbility::own(ability))
        })
        .unwrap_or_else(|| panic!("ability {ability} not offered in {d:?}"));
    g.choose(index);
}

/// Moves the permanent in `slot` to its owner's graveyard.
fn bury(g: &mut Game, slot: Slot) {
    g.current();
    let (s, t) = (&mut g.s, &g.t);
    move_one(s, t, &mut g.x.events, slot, Zone::Graveyard, Reason::Effect).unwrap();
}

/// "Creatures are lands and lose their other card types."
static PETRIFY: CardDef = card(
    "Test Petrify",
    &[
        free(Types::ENCHANTMENT).abilities(&[Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::Types(Types::CREATURE)),
            condition: None,
            modifications: &[Modification::SetTypes(Types::LAND)],
        })]),
    ],
);

/// A game in which I control a sculptor and one bear, and they control two, with the sectors
/// given: mine, then theirs.
fn assigned(mine: Opt, theirs: [Opt; 2]) -> (Game, Slot, Slot, [Slot; 2]) {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let sculptor = g.give(me, SCULPTOR.name, Zone::Battlefield);
    let bear = g.give(me, BEAR.name, Zone::Battlefield);
    let others = [(); 2].map(|()| g.give(them, BEAR.name, Zone::Battlefield));
    // The opponent assigns first, whoever's turn it is.
    assign(&mut g, them, others[0], theirs[0]);
    assign(&mut g, them, others[1], theirs[1]);
    assign(&mut g, me, bear, mine);
    nothing_asked(&mut g);
    (g, sculptor, bear, others)
}

#[test]
fn a_player_without_a_sculptor_assigns_first_and_each_creature_keeps_its_sector() {
    let (mut g, _, bear, others) = assigned(BETA, [ALPHA, GAMMA]);
    assert!(g.t.can(Capability::Sectors));
    assert_eq!(g.s.sector_of(bear), Some(Sector::Beta));
    assert_eq!(g.s.sector_of(others[0]), Some(Sector::Alpha));
    assert_eq!(g.s.sector_of(others[1]), Some(Sector::Gamma));
    // One that enters later is asked about alone.
    let late = g.give(g.me, BEAR.name, Zone::Battlefield);
    let me = g.me;
    assign(&mut g, me, late, ALPHA);
    nothing_asked(&mut g);
}

/// With a sculptor on each side the active player assigns first (see CR 101.4), and a creature
/// with space sculptor is assigned as any other.
#[test]
fn with_two_sculptors_the_active_player_assigns_first() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let theirs = g.give(them, SHAPER.name, Zone::Battlefield);
    let mine = g.give(me, SHAPER.name, Zone::Battlefield);
    assign(&mut g, me, mine, ALPHA);
    assign(&mut g, them, theirs, ALPHA);
    nothing_asked(&mut g);
    // The sectors stay with one of the two.
    bury(&mut g, mine);
    nothing_asked(&mut g);
    assert_eq!(g.s.sector_of(theirs), Some(Sector::Alpha));
}

#[test]
fn a_game_with_no_sculptor_on_the_battlefield_asks_nothing() {
    let mut g = game();
    let me = g.me;
    let bear = g.give(me, BEAR.name, Zone::Battlefield);
    nothing_asked(&mut g);
    assert_eq!(g.s.sector_of(bear), None);
}

/// CR 702.158b: a designation ends once nothing with space sculptor is left, and creatures are
/// assigned anew for the next one.
#[test]
fn sectors_end_with_the_last_sculptor() {
    let (mut g, sculptor, bear, others) = assigned(BETA, [ALPHA, GAMMA]);
    let (me, them) = (g.me, g.them);
    bury(&mut g, sculptor);
    nothing_asked(&mut g);
    assert!(!g.s.has_sectors());
    g.give(them, SCULPTOR.name, Zone::Battlefield);
    assign(&mut g, me, bear, GAMMA);
    assign(&mut g, them, others[0], GAMMA);
    assign(&mut g, them, others[1], BETA);
    nothing_asked(&mut g);
}

/// A sculptor that loses its abilities no longer has space sculptor.
#[test]
fn sectors_end_when_the_sculptor_loses_its_abilities() {
    let mut g = game();
    let me = g.me;
    let shaper = g.give(me, SHAPER.name, Zone::Battlefield);
    assign(&mut g, me, shaper, ALPHA);
    g.give(me, HUMBLE.name, Zone::Battlefield);
    nothing_asked(&mut g);
    assert!(!g.s.has_sectors());
}

/// The only sculptor is exiled and returned by one spell, so for a moment nothing had space
/// sculptor and every creature is assigned anew.
#[test]
fn sectors_end_when_the_only_sculptor_leaves_and_returns_at_once() {
    let (mut g, sculptor, bear, others) = assigned(BETA, [ALPHA, GAMMA]);
    let (me, them) = (g.me, g.them);
    cast(&mut g, BLINK.name, Some(sculptor));
    assign(&mut g, them, others[0], BETA);
    assign(&mut g, them, others[1], BETA);
    assign(&mut g, me, bear, ALPHA);
    nothing_asked(&mut g);
}

/// Exiling and returning a creature instead makes only that one a new object with no sector.
#[test]
fn a_returned_creature_is_assigned_anew_and_the_others_keep_their_sectors() {
    let (mut g, _, bear, others) = assigned(BETA, [ALPHA, GAMMA]);
    let me = g.me;
    cast(&mut g, BLINK.name, Some(bear));
    let returned =
        g.s.battlefield().iter().copied().find(|&slot| {
            g.s.controller(slot) == me && g.s.definition_name(&g.t, slot) == BEAR.name
        });
    assign(&mut g, me, returned.unwrap(), GAMMA);
    nothing_asked(&mut g);
    assert_eq!(g.s.sector_of(others[0]), Some(Sector::Alpha));
}

#[test]
fn a_creature_keeps_its_sector_under_another_player() {
    let (mut g, _, _, others) = assigned(BETA, [ALPHA, GAMMA]);
    cast(&mut g, THEFT.name, Some(others[1]));
    nothing_asked(&mut g);
    assert_eq!(g.s.controller(others[1]), g.me);
    assert_eq!(g.s.sector_of(others[1]), Some(Sector::Gamma));
}

/// A permanent that stops being a creature keeps its designation, but "each creature in the
/// sector" leaves it out until it is one again (see CR 702.158b, see CR 702.158d).
#[test]
fn a_permanent_that_stops_being_a_creature_keeps_its_sector() {
    let (mut g, sculptor, bear, others) = assigned(BETA, [BETA, GAMMA]);
    let me = g.me;
    let petrify = g.give(me, PETRIFY.name, Zone::Battlefield);
    nothing_asked(&mut g);
    assert!(!g.s.derived(bear).types.contains(Types::CREATURE));
    assert_eq!(g.s.sector_of(bear), Some(Sector::Beta));
    activate(&mut g, sculptor, 1);
    g.pass_both();
    g.pick(BETA);
    nothing_asked(&mut g);
    bury(&mut g, petrify);
    nothing_asked(&mut g);
    for (slot, sector) in [
        (bear, Sector::Beta),
        (others[0], Sector::Beta),
        (others[1], Sector::Gamma),
    ] {
        assert_eq!(g.s.sector_of(slot), Some(sector));
        assert_eq!(g.s.power(&g.t, slot), 2);
    }
}

/// The designation is not part of the copiable values (CR 702.158b).
#[test]
fn a_copy_of_a_creature_is_assigned_on_its_own() {
    let (mut g, _, bear, _) = assigned(BETA, [ALPHA, GAMMA]);
    let me = g.me;
    cast(&mut g, TWIN.name, Some(bear));
    let copy = (g.s.battlefield().iter().copied())
        .find(|&slot| g.s.object(slot).is_token())
        .unwrap();
    assert_eq!(g.s.sector_of(copy), None);
    assign(&mut g, me, copy, ALPHA);
    nothing_asked(&mut g);
    assert_eq!(g.s.sector_of(bear), Some(Sector::Beta));
}

#[test]
fn counters_go_on_the_creatures_of_the_chosen_sector_whoever_controls_them() {
    let (mut g, sculptor, bear, others) = assigned(GAMMA, [ALPHA, GAMMA]);
    activate(&mut g, sculptor, 1);
    g.pass_both();
    let d = g.decide();
    assert_eq!(d.prompt.purpose, Purpose::Sector);
    assert_eq!((d.player, d.about.is_empty()), (g.me, true));
    g.pick(GAMMA);
    assert_eq!(g.s.power(&g.t, bear), 3);
    assert_eq!(g.s.power(&g.t, others[0]), 2);
    assert_eq!(g.s.power(&g.t, others[1]), 3);
}

#[test]
fn a_sector_with_no_creatures_may_be_chosen() {
    let (mut g, sculptor, bear, others) = assigned(ALPHA, [ALPHA, ALPHA]);
    activate(&mut g, sculptor, 1);
    g.pass_both();
    g.pick(BETA);
    nothing_asked(&mut g);
    for slot in [bear, others[0], others[1]] {
        assert_eq!(g.s.power(&g.t, slot), 2);
    }
}

/// The planeswalker is put into the graveyard for its loyalty while its ability waits, and the
/// ability's source had space sculptor, so the sectors last until it has resolved.
#[test]
fn sectors_outlast_the_sculptor_while_its_ability_waits() {
    let (mut g, sculptor, bear, others) = assigned(BETA, [ALPHA, BETA]);
    let (me, them) = (g.me, g.them);
    activate(&mut g, sculptor, 2);
    // Nobody can do anything but pass, so the next question is the one the ability asks.
    let d = g.decide();
    assert_eq!(d.prompt.purpose, Purpose::Sector, "{d:?}");
    assert!(d.about.is_empty(), "{d:?}");
    assert!(!g.s.battlefield().contains(&sculptor));
    assert_eq!(g.s.sector_of(bear), Some(Sector::Beta));
    g.pick(BETA);
    nothing_asked(&mut g);
    let bears = |player| {
        (g.s.battlefield().iter())
            .filter(|&&slot| g.s.controller(slot) == player)
            .count()
    };
    assert_eq!((bears(me), bears(them)), (0, 1));
    assert!(g.s.battlefield().contains(&others[0]));
    assert!(!g.s.has_sectors());
}

/// The waiting ability keeps the sectors that creatures have, but only a permanent with space
/// sculptor has new ones assigned (see CR 704.5u). A creature that enters meanwhile is in no
/// sector, so the ability misses it.
#[test]
fn a_creature_that_enters_while_only_the_ability_is_left_has_no_sector() {
    let (mut g, sculptor, bear, _) = assigned(BETA, [ALPHA, BETA]);
    let me = g.me;
    activate(&mut g, sculptor, 2);
    bury(&mut g, sculptor);
    assert_eq!(g.s.stack().len(), 1);
    let late = g.give(me, BEAR.name, Zone::Battlefield);
    let d = g.decide();
    assert_eq!(d.prompt.purpose, Purpose::Sector, "{d:?}");
    assert!(d.about.is_empty(), "{d:?}");
    assert_eq!(g.s.sector_of(late), None);
    g.pick(BETA);
    nothing_asked(&mut g);
    assert!(!g.s.battlefield().contains(&bear));
    assert!(g.s.battlefield().contains(&late));
    assert!(!g.s.has_sectors());
}

/// Attacks with `bear` and returns the creatures that may block it.
fn blockers(g: &mut Game, bear: Slot) -> Vec<Slot> {
    loop {
        let d = g.decide();
        match d.kind {
            DecisionKind::Priority => g.choose(Choice(0)),
            DecisionKind::Attacker => {
                g.pick(Opt::attack(bear));
                if g.current().kind == DecisionKind::Attacker {
                    g.pick(Opt::Done);
                }
                break;
            }
            _ => panic!("{d:?}"),
        }
    }
    let them = g.them;
    (g.s.battlefield().iter().copied())
        .filter(|&slot| {
            g.s.controller(slot) == them && vellum_rules::combat::can_block(&g.s, &g.t, slot, bear)
        })
        .collect()
}

#[test]
fn a_creature_is_blocked_only_from_its_own_sector_this_turn() {
    let (mut g, sculptor, bear, others) = assigned(BETA, [ALPHA, BETA]);
    activate(&mut g, sculptor, 0);
    g.pass_both();
    assert_eq!(blockers(&mut g, bear), [others[1]]);
}

/// The restriction reads the sectors as blockers are declared, so it covers a creature that
/// enters after the ability resolved, and one that enters in the attacker's sector may block.
#[test]
fn a_creature_that_enters_later_blocks_only_within_its_sector() {
    for (sector, blocks) in [(ALPHA, false), (BETA, true)] {
        let (mut g, sculptor, bear, _) = assigned(BETA, [ALPHA, GAMMA]);
        activate(&mut g, sculptor, 0);
        g.pass_both();
        let them = g.them;
        let late = g.give(them, BEAR.name, Zone::Battlefield);
        assign(&mut g, them, late, sector);
        let expected: &[Slot] = if blocks { &[late] } else { &[] };
        assert_eq!(blockers(&mut g, bear), expected);
    }
}

#[test]
fn sectors_alone_restrict_no_blocks() {
    let (mut g, _, bear, others) = assigned(BETA, [ALPHA, BETA]);
    assert_eq!(blockers(&mut g, bear), others);
}

/// Once the sectors have ended the attacker is in none of them, and anything may block it.
#[test]
fn the_restriction_stops_with_the_sectors() {
    let (mut g, sculptor, bear, others) = assigned(BETA, [ALPHA, GAMMA]);
    activate(&mut g, sculptor, 0);
    g.pass_both();
    bury(&mut g, sculptor);
    assert_eq!(blockers(&mut g, bear), others);
}

#[test]
fn the_restriction_ends_with_the_turn() {
    let (mut g, sculptor, bear, _) = assigned(BETA, [ALPHA, GAMMA]);
    let (me, them) = (g.me, g.them);
    activate(&mut g, sculptor, 0);
    g.pass_both();
    let of_kind = g.t.rules_of(RuleKind::BlocksSameSector);
    assert!(!g.s.rules_for(me).common(of_kind).is_empty());
    assert!(!g.s.rules_for(them).common(of_kind).is_empty());
    while g.s.turn().active() == me {
        let d = g.decide();
        let c = (0..d.len() as u16)
            .map(Choice)
            .find(|&c| matches!(d.candidates.option(c), Some(Opt::Pass | Opt::Done)))
            .unwrap_or(Choice(0));
        g.choose(c);
    }
    g.current();
    assert!(g.s.rules_for(me).common(of_kind).is_empty());
    assert_eq!(g.s.sector_of(bear), Some(Sector::Beta));
}

/// Puts a stack of `count` identical tokens and a sculptor on the battlefield of a large game, has
/// each token assigned to the sector `sector_of` numbers for it, and counts the tokens in each.
fn assign_stack(count: u64, sector_of: impl Fn(u64) -> u16) -> [u64; 3] {
    const LARGE_DECK: &Decklist = &[(55, "Test Land"), (4, "Test Sculptor"), (1, "Test Muster")];
    let (t, mut s) = large_game_of(&CARDS, LARGE_DECK);
    // Each token takes a decision, and a player's game sets no lower limit on them.
    s.set_profile(Profile {
        limits: Limits::PLAYER,
        ..s.profile()
    });
    let me = s.turn().active();
    put_token_stack_on_battlefield(&t, &mut s, me, &TOKEN, count);
    let sculptor = (s.library(me).iter().copied())
        .find(|&slot| s.definition_name(&t, slot) == SCULPTOR.name)
        .unwrap();
    s.board().place(sculptor, Zone::Battlefield).unwrap();
    s.board()
        .set_counters(sculptor, CounterKind::Loyalty, 5)
        .unwrap();
    let mut x = Scratch::new();
    let mut asked = 0;
    loop {
        let d = match next(&mut s, &t, &mut x, &mut Replay) {
            Step::Decide(d) => d,
            Step::Over(o) => panic!("the game ended after {asked} answers: {o:?}"),
        };
        if d.prompt.purpose != Purpose::Sector {
            break;
        }
        let c = Choice(sector_of(asked));
        apply(&mut s, &t, &mut x, &mut Replay, c);
        asked += 1;
    }
    assert_eq!(asked, count);
    Sector::ALL.map(|sector| {
        (s.battlefield().iter())
            .filter(|&&slot| s.sector_of(slot) == Some(sector))
            .map(|&slot| s.multiplicity(slot))
            .sum::<u64>()
    })
}

/// Identical tokens share one place in a large game, and each is assigned on its own.
#[test]
fn each_token_of_a_stack_is_assigned_on_its_own() {
    assert_eq!(assign_stack(3, |n| if n < 2 { 0 } else { 2 }), [2, 0, 1]);
}

/// A stack may hold more tokens than the game has places for apart from each other.
#[test]
fn a_stack_larger_than_the_token_pool_is_assigned() {
    assert_eq!(assign_stack(600, |n| (n % 3) as u16), [200, 200, 200]);
}
