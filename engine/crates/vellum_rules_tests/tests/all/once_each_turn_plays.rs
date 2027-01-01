//! A permission to play one land or cast one spell each turn from the top of a library
//! ([`Governed::PlayFromLibraryTopOnceEachTurn`]) with an ability linked to it, and one from a
//! graveyard for some lands ([`Ability::play_matching_from_graveyard_each_turn`]) whose card gains
//! "If this permanent would leave the battlefield, exile it instead"
//! ([`Replacement::THIS_LEAVES_EXILED`]). Tested with test-only cards.

use vellum_card::effect::build::gain_life;
use vellum_card::prelude::{
    Ability, CardDef, Face, Filter, Governed, GraveyardLandPlay, GraveyardPlay, Keywords,
    LayerSpec, ManaCost, Modification, Objects, Players, Purpose, Replacement, RuleChange,
    Supertypes, Trigger, Types, When, Zone as CardZone, card,
};

use super::LAND;
use super::cast::{BEAR, Game, cast};
use crate::facade::ids::Slot;
use crate::facade::replacement::event::{self, Reason, Sink};
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, Decklist, Opt, Profile};

const fn rule(what: Governed) -> RuleChange {
    RuleChange {
        players: Players::You,
        what,
        when: When::AsUsual,
    }
}

/// "Once each turn, you may play a historic land or cast a historic spell from the top of your
/// library. When you do, you gain 1 life."
static ONCE: CardDef = card(
    "Test Once Top",
    &[Face::EMPTY.types(Types::ENCHANTMENT).abilities(&[
        Ability::rule_change(&rule(Governed::PlayFromLibraryTopOnceEachTurn {
            cards: Filter::Historic,
        })),
        Ability::triggered(&Trigger::plays_this_way(Players::You, Filter::Any))
            .effect(&gain_life(Players::You, 1)),
    ])],
);
/// "You may play lands and cast spells from the top of your library."
static ALWAYS: CardDef = card(
    "Test Always Top",
    &[Face::EMPTY.types(Types::ENCHANTMENT).abilities(&[
        Ability::rule_change(&rule(Governed::PlayLandsFrom(CardZone::Library))),
        Ability::rule_change(&rule(Governed::CastFromLibraryTop {
            spells: Filter::Any,
            pay_life: false,
        })),
    ])],
);
/// "Once each turn, you may cast a spell from the top of your library."
static UNLINKED: CardDef = card(
    "Test Unlinked Top",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&rule(
            Governed::CastFromLibraryTopOnceEachTurn {
                spells: Filter::Any,
            },
        ))])],
);
/// "Once during each of your turns, you may play a historic land or cast a historic permanent spell
/// from your graveyard. If you do, it gains 'If this permanent would leave the battlefield, exile it
/// instead of putting it anywhere else.'"
static BURIED: CardDef = card(
    "Test Buried",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::play_matching_from_graveyard_each_turn(
            &GraveyardLandPlay {
                play: GraveyardPlay {
                    spells: Filter::All(&[Filter::Historic, Filter::Types(Types::PERMANENT)]),
                    changed: &[Modification::grant(0)],
                },
                lands: Filter::Historic,
            },
        )])
        .grants(&[Ability::replacing(&Replacement::THIS_LEAVES_EXILED)])],
);
/// "Creatures lose all abilities."
static HUMBLER: CardDef = card(
    "Test Humbler",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::All {
                zone: CardZone::Battlefield,
                filter: Filter::Types(Types::CREATURE),
            },
            condition: None,
            modifications: &[Modification::LoseAllAbilities],
        })])],
);
/// A free 1/1 artifact creature with flash.
static SCOUT: CardDef = card(
    "Test Scout",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ARTIFACT.union(Types::CREATURE))
        .power_toughness(1, 1)
        .keywords(Keywords::FLASH)],
);
/// A legendary land.
static KEEP: CardDef = card(
    "Test Keep",
    &[Face::EMPTY
        .types(Types::LAND)
        .supertypes(Supertypes::LEGENDARY)],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &BEAR, &UNLINKED, &ONCE, &ALWAYS, &BURIED, &HUMBLER, &SCOUT, &KEEP,
]);
const DECK: &Decklist = &[
    (30, "Test Land"),
    (4, "Test Bear"),
    (4, "Test Unlinked Top"),
    (4, "Test Once Top"),
    (4, "Test Always Top"),
    (4, "Test Buried"),
    (4, "Test Humbler"),
    (10, "Test Scout"),
    (10, "Test Keep"),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

fn offers(g: &mut Game, opt: Opt) -> bool {
    let d = g.current();
    (0..d.len()).any(|i| d.candidates.option(Choice(i as u16)) == Some(opt))
}

fn moves(g: &mut Game, slot: Slot, to: Zone) {
    event::move_one(&mut g.s, &g.t, &mut Sink::off(), slot, to, Reason::Effect).expect("room");
}

/// Resolves everything on the stack.
fn settle(g: &mut Game) {
    g.current();
    while !g.s.stack().is_empty() {
        g.pass_both();
        g.current();
    }
}

fn life(g: &Game) -> i64 {
    i64::from(g.s.player(g.me).life())
}

#[test]
fn a_land_and_a_spell_share_the_use_of_a_turn_and_either_triggers() {
    for land_first in [true, false] {
        let mut g = game();
        let me = g.me;
        g.give(me, ONCE.name, Zone::Battlefield);
        let before = life(&g);
        let common = g.on_top(me, "Test Land");
        assert!(!offers(&mut g, Opt::PlayLand(common)), "no historic land");
        let names = if land_first {
            ["Test Keep", "Test Scout"]
        } else {
            ["Test Scout", "Test Keep"]
        };
        let play = |slot, land| {
            if land {
                Opt::PlayLand(slot)
            } else {
                cast(slot)
            }
        };
        let first = g.on_top(me, names[0]);
        assert!(offers(&mut g, play(first, land_first)));
        g.pick(play(first, land_first));
        settle(&mut g);
        assert_eq!(life(&g), before + 1);
        assert_eq!(g.s.object(first).zone(), Zone::Battlefield);
        let second = g.on_top(me, names[1]);
        assert!(!offers(&mut g, play(second, !land_first)));
    }
}

#[test]
fn a_spell_uses_it_on_an_opponents_turn_and_a_land_does_not() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    g.give(me, ONCE.name, Zone::Battlefield);
    g.main(them);
    let keep = g.on_top(me, "Test Keep");
    g.current();
    g.pick(Opt::Pass);
    assert!(!offers(&mut g, Opt::PlayLand(keep)));
    let before = life(&g);
    let scout = g.on_top(me, "Test Scout");
    g.pick(cast(scout));
    settle(&mut g);
    assert_eq!(life(&g), before + 1);
}

/// The permission with the linked ability is used though another one lets the player do the same.
#[test]
fn a_permission_that_triggers_is_used_before_one_without_a_limit() {
    let mut g = game();
    let me = g.me;
    g.give(me, ONCE.name, Zone::Battlefield);
    g.give(me, ALWAYS.name, Zone::Battlefield);
    let before = life(&g);
    let first = g.on_top(me, "Test Keep");
    g.pick(Opt::PlayLand(first));
    settle(&mut g);
    assert_eq!(life(&g), before + 1);
    let second = g.on_top(me, "Test Scout");
    assert!(offers(&mut g, cast(second)));
    g.pick(cast(second));
    settle(&mut g);
    assert_eq!(life(&g), before + 1, "cast under the other permission");
}

/// Two permissions for one cast each turn differ where an ability triggers on the use of one, so the
/// caster is asked which the first spell uses, and the second spell uses the other.
#[test]
fn the_caster_chooses_between_a_permission_that_triggers_and_another() {
    for linked_first in [true, false] {
        let mut g = game();
        let me = g.me;
        let linked = g.give(me, ONCE.name, Zone::Battlefield);
        let other = g.give(me, UNLINKED.name, Zone::Battlefield);
        let before = life(&g);
        let scout = g.on_top(me, "Test Scout");
        g.pick(cast(scout));
        assert_eq!(g.current().prompt.purpose, Purpose::PlayPermission);
        g.pick(Opt::Object(if linked_first { linked } else { other }));
        settle(&mut g);
        assert_eq!(life(&g), before + i64::from(linked_first));
        let scout = g.on_top(me, "Test Scout");
        g.pick(cast(scout));
        settle(&mut g);
        assert_eq!(life(&g), before + 1, "each was used once");
        let scout = g.on_top(me, "Test Scout");
        assert!(!g.offers_cast(scout));
    }
}

/// A permission without a limit that does the same for the spell leaves no use for one for each
/// turn, so nothing is asked and nothing is used up.
#[test]
fn a_permission_without_a_limit_leaves_only_those_that_trigger() {
    let mut g = game();
    let me = g.me;
    g.give(me, ONCE.name, Zone::Battlefield);
    g.give(me, UNLINKED.name, Zone::Battlefield);
    let always = g.give(me, ALWAYS.name, Zone::Battlefield);
    let before = life(&g);
    for _ in 0..2 {
        let scout = g.on_top(me, "Test Scout");
        g.pick(cast(scout));
        settle(&mut g);
        assert_eq!(life(&g), before + 1);
    }
    moves(&mut g, always, Zone::Graveyard);
    let scout = g.on_top(me, "Test Scout");
    assert!(g.offers_cast(scout), "the one without an ability is unused");
}

#[test]
fn each_permanent_gives_a_use_of_its_own() {
    let mut g = game();
    let me = g.me;
    g.give(me, ONCE.name, Zone::Battlefield);
    g.give(me, ONCE.name, Zone::Battlefield);
    let before = life(&g);
    for uses in 1..=2 {
        let scout = g.on_top(me, "Test Scout");
        g.pick(cast(scout));
        settle(&mut g);
        assert_eq!(life(&g), before + uses);
    }
    let scout = g.on_top(me, "Test Scout");
    assert!(!g.offers_cast(scout));
}

#[test]
fn a_card_from_the_graveyard_is_exiled_wherever_it_would_go() {
    for to in [Zone::Hand, Zone::Library, Zone::Graveyard] {
        let mut g = game();
        let me = g.me;
        g.give(me, BURIED.name, Zone::Battlefield);
        let common = g.give(me, "Test Land", Zone::Graveyard);
        let keep = g.give(me, "Test Keep", Zone::Graveyard);
        assert!(!offers(&mut g, Opt::PlayLand(common)));
        g.pick(Opt::PlayLand(keep));
        g.current();
        moves(&mut g, keep, to);
        assert_eq!(g.s.object(keep).zone(), Zone::Exile, "{to:?}");
    }
}

/// It is an ability that the permanent has, so losing all abilities ends it.
#[test]
fn a_permanent_that_lost_its_abilities_is_not_exiled() {
    for humbled in [false, true] {
        let mut g = game();
        let me = g.me;
        g.give(me, BURIED.name, Zone::Battlefield);
        let scout = g.give(me, "Test Scout", Zone::Graveyard);
        g.pick(cast(scout));
        settle(&mut g);
        if humbled {
            g.give(me, HUMBLER.name, Zone::Battlefield);
        }
        g.current();
        moves(&mut g, scout, Zone::Hand);
        let expected = if humbled { Zone::Hand } else { Zone::Exile };
        assert_eq!(g.s.object(scout).zone(), expected);
    }
}
