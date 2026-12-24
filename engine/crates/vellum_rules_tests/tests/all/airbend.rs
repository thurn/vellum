//! Airbend (CR 701.65): permanents and spells are exiled together, the owner of each card may
//! cast it for {2} rather than its mana cost for as long as it stays in exile, and the player
//! who followed the instruction airbent once if it exiled anything.

use vellum_card::prelude::*;
use vellum_card::{Act, Acts};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::ids::{Seat, Slot};
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};

static ANY_PERMANENT: TargetSpec = TargetSpec::permanent(Filter::Any);
static AIRBEND: CardDef = card(
    "Test Airbend",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .target(&ANY_PERMANENT)
            .effect(&airbend(target()))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
static AIRBEND_ALL: CardDef = card(
    "Test Airbend All",
    &[Face {
        types: Types::SORCERY,
        abilities: &[Ability::spell().effect(&airbend(permanents(Filter::Types(Types::CREATURE))))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
/// A creature of {5}{W}{W}, which no test here has the mana for.
static GIANT: CardDef = card(
    "Test Giant",
    &[Face {
        cost: ManaCost::new(5, [2, 0, 0, 0, 0, 0]),
        types: Types::CREATURE,
        power: Some(7),
        toughness: Some(7),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
/// {X}{U} creature with a kicker of {1} that gains 3 life for its kicker, and as much life as X.
static HYDRA: CardDef = card(
    "Test Hydra",
    &[Face {
        cost: ManaCost {
            x: 1,
            ..ManaCost::new(0, [0, 1, 0, 0, 0, 0])
        },
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        casting: &[
            CastingOption::Kicker {
                cost: ManaCost::generic(1),
                min_x: 0,
                parts: &[],
            },
            CastingOption::Evoke {
                cost: ManaCost::NONE,
                parts: &[],
            },
        ],
        abilities: &[
            when_enters(&gain_life(you(), 3)).only_if(&Condition::Paid(CastingKind::Kicker)),
            Ability::evoke(),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
static BOUNCE_ALL: CardDef = card(
    "Test Recall",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell().effect(&return_to_hand(Objects::All {
            zone: Zone::Exile,
            filter: Filter::Any,
        }))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
static GOBLIN: CardDef = card(
    "Test Goblin",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        ..Face::EMPTY
    }],
);
static MAKE_GOBLIN: CardDef = CardDef {
    tokens: &[&GOBLIN],
    ..card(
        "Test Make Goblin",
        &[Face {
            types: Types::SORCERY,
            abilities: &[Ability::spell().effect(&create_tokens(you(), &GOBLIN, 1))],
            has_mana_cost: true,
            ..Face::EMPTY
        }],
    )
};

static AIRBEND_SPELL: CardDef = card(
    "Test Airbend Spell",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .target(&TargetSpec::one(TargetKind::Spell, Filter::Any))
            .effect(&airbend(target()))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
static AIRBEND_BOTH: CardDef = card(
    "Test Airbend Both",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .target(&TargetSpec::one(TargetKind::SpellOrPermanent, Filter::Any).range(2, 2))
            .effect(&airbend(target()))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
/// "This spell can't be countered. You gain 5 life."
static STURDY: CardDef = card(
    "Test Sturdy",
    &[Face {
        types: Types::INSTANT,
        abilities: &[
            Ability::rule_change(&RuleChange {
                players: Players::EachPlayer,
                what: Governed::Counter(Objects::This),
                when: When::Never,
            }),
            Ability::spell().effect(&gain_life(you(), 5)),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
static COPY: CardDef = card(
    "Test Copy",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .target(&TargetSpec::one(TargetKind::Spell, Filter::Any))
            .effect(&copy_spell(target()))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
/// "Whenever you airbend, you gain 1 life."
static WATCHER: CardDef = card(
    "Test Watcher",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::triggered(&Trigger::player_acts(
            Players::You,
            Acts::of(Act::Airbends),
        ))
        .effect(&gain_life(you(), 1))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &AIRBEND,
    &AIRBEND_ALL,
    &GIANT,
    &HYDRA,
    &BOUNCE_ALL,
    &MAKE_GOBLIN,
    &AIRBEND_SPELL,
    &AIRBEND_BOTH,
    &STURDY,
    &COPY,
    &WATCHER,
]);
const DECK: &Decklist = &[
    (16, "Test Land"),
    (2, "Test Airbend"),
    (2, "Test Airbend All"),
    (2, "Test Giant"),
    (2, "Test Hydra"),
    (2, "Test Recall"),
    (2, "Test Make Goblin"),
    (1, "Test Airbend Spell"),
    (1, "Test Airbend Both"),
    (2, "Test Sturdy"),
    (1, "Test Copy"),
    (2, "Test Watcher"),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// I cast the card named `name` from my hand and it resolves, choosing `target` if asked.
fn resolve(g: &mut Game, name: &str, target: Option<Slot>) {
    let spell = g.give(g.me, name, Zone::Hand);
    g.pick(cast(spell));
    if let Some(target) = target
        && g.current().kind == DecisionKind::Target
    {
        g.pick_object(target);
    }
    g.pass_both();
}

fn lands(g: &mut Game, player: impl Fn(&Game) -> Seat, count: usize) {
    let player = player(g);
    for _ in 0..count {
        g.give(player, LAND.name, Zone::Battlefield);
    }
}

/// The casting options with which the open decision offers casting `slot`.
fn casts_of(g: &mut Game, slot: Slot) -> Vec<Castings> {
    let d = g.current();
    (0..d.len())
        .filter_map(|i| match d.candidates.option(Choice(i as u16)) {
            Some(Opt::Cast { slot: s, costs, .. }) if s == slot => Some(costs),
            _ => None,
        })
        .collect()
}

fn untapped_lands(g: &Game) -> usize {
    g.s.battlefield()
        .iter()
        .filter(|&&slot| {
            g.s.types(&g.t, slot).contains(Types::LAND) && !g.s.object(slot).is_tapped()
        })
        .count()
}

#[test]
fn the_owner_and_not_the_controller_casts_the_card_for_two() {
    let mut g = game();
    let giant = g.give(g.them, GIANT.name, Zone::Battlefield);
    g.s.board().set_controller(giant, g.me);
    resolve(&mut g, AIRBEND.name, Some(giant));
    assert_eq!(g.s.object(giant).zone(), Zone::Exile);

    lands(&mut g, |g| g.me, 7);
    lands(&mut g, |g| g.them, 1);
    g.main(g.me);
    assert!(!g.offers_cast(giant), "its controller doesn't own it");
    g.main(g.them);
    assert!(!g.offers_cast(giant), "one land doesn't pay {{2}}");
    lands(&mut g, |g| g.them, 1);
    g.at(g.them, TurnStep::Upkeep);
    assert!(!g.offers_cast(giant), "airbend gives it no flash");
    g.main(g.them);
    g.pick(cast(giant));
    g.pass_both();
    assert_eq!(g.s.object(giant).zone(), Zone::Battlefield);
    assert_eq!(g.s.controller(giant), g.them);
    assert_eq!(untapped_lands(&g), 7, "it cost its owner both lands");
}

/// Its caster keeps the priority, so the spell waits on the stack.
fn put_on_stack(g: &mut Game, name: &str) -> Slot {
    let spell = g.give(g.me, name, Zone::Hand);
    g.pick(cast(spell));
    spell
}

#[test]
fn a_spell_that_cannot_be_countered_is_exiled_and_cast_again() {
    let mut g = game();
    let before = g.s.player(g.me).life();
    let sturdy = put_on_stack(&mut g, STURDY.name);
    resolve(&mut g, AIRBEND_SPELL.name, Some(sturdy));
    assert!(g.s.stack().is_empty());
    assert_eq!(g.s.object(sturdy).zone(), Zone::Exile);
    assert_eq!(g.s.player(g.me).life(), before, "it did not resolve");

    lands(&mut g, |g| g.me, 2);
    g.pick(cast(sturdy));
    assert_eq!(untapped_lands(&g), 0, "it costs {{2}}");
    g.pass_both();
    assert_eq!(g.s.player(g.me).life(), before + 5);
    assert_eq!(g.s.object(sturdy).zone(), Zone::Graveyard);
}

#[test]
fn a_copy_of_a_spell_grants_nothing_but_was_airbent() {
    let mut g = game();
    g.give(g.me, WATCHER.name, Zone::Battlefield);
    let before = g.s.player(g.me).life();
    let sturdy = put_on_stack(&mut g, STURDY.name);
    resolve(&mut g, COPY.name, Some(sturdy));
    let copy = g.s.stack().last().expect("the copy");
    let copy = copy.spell().expect("a spell").slot;
    assert_ne!(copy, sturdy);
    resolve(&mut g, AIRBEND_SPELL.name, Some(copy));
    assert_eq!(g.s.cast_permissions().count(), 0);
    assert_eq!(g.s.stack().len(), 2, "the original and the trigger");
    g.pass_both();
    assert_eq!(g.s.player(g.me).life(), before + 1, "a copy is an object");
    g.pass_both();
    assert_eq!(g.s.player(g.me).life(), before + 6, "the original resolved");
}

#[test]
fn a_spell_and_a_permanent_are_airbent_by_one_instruction() {
    let mut g = game();
    g.give(g.me, WATCHER.name, Zone::Battlefield);
    let giant = g.give(g.them, GIANT.name, Zone::Battlefield);
    let sturdy = put_on_stack(&mut g, STURDY.name);
    let both = g.give(g.me, AIRBEND_BOTH.name, Zone::Hand);
    g.pick(cast(both));
    g.pick_object(giant);
    g.pick_object(sturdy);
    g.pass_both();
    let players: Vec<(Slot, Seat)> =
        g.s.cast_permissions()
            .map(|p| (p.card.slot, p.terms.player))
            .collect();
    assert_eq!(players.len(), 2);
    assert!(players.contains(&(giant, g.them)) && players.contains(&(sturdy, g.me)));
    assert_eq!(g.s.stack().len(), 1, "one trigger for the two");
}

#[test]
fn three_objects_are_one_act_and_no_object_is_none() {
    let mut g = game();
    g.give(g.me, WATCHER.name, Zone::Battlefield);
    g.give(g.them, WATCHER.name, Zone::Battlefield);
    let lives = |g: &Game| (g.s.player(g.me).life(), g.s.player(g.them).life());
    let (mine, theirs) = lives(&g);
    // No creature is on the battlefield.
    resolve(&mut g, AIRBEND_ALL.name, None);
    assert!(g.s.stack().is_empty());

    for (player, name) in [(g.me, GIANT.name), (g.me, HYDRA.name), (g.them, GIANT.name)] {
        g.give(player, name, Zone::Battlefield);
    }
    resolve(&mut g, AIRBEND_ALL.name, None);
    assert_eq!(g.s.cast_permissions().count(), 3);
    assert_eq!(g.s.stack().len(), 1);
    g.pass_both();
    assert_eq!(lives(&g), (mine + 1, theirs), "only the player who airbent");
}

#[test]
fn a_token_grants_nothing_and_a_land_cannot_be_cast() {
    let mut g = game();
    resolve(&mut g, MAKE_GOBLIN.name, None);
    let token = *g.s.battlefield().iter().next().expect("the token");
    resolve(&mut g, AIRBEND.name, Some(token));
    assert_eq!(g.s.cast_permissions().count(), 0);

    // The only permanent, so that no other land of the same name is offered in its place.
    let land = g.give(g.me, LAND.name, Zone::Battlefield);
    resolve(&mut g, AIRBEND.name, Some(land));
    lands(&mut g, |g| g.me, 4);
    assert_eq!(g.s.object(land).zone(), Zone::Exile);
    g.main(g.me);
    assert!(!g.offers_cast(land));
    let d = g.current();
    assert!(
        (0..d.len()).all(|i| d.candidates.option(Choice(i as u16)) != Some(Opt::PlayLand(land))),
        "nor played: {d:?}"
    );
}

#[test]
fn x_is_zero_and_the_kicker_is_the_only_other_cost_to_choose() {
    let mut g = game();
    let hydra = g.give(g.me, HYDRA.name, Zone::Battlefield);
    resolve(&mut g, AIRBEND.name, Some(hydra));
    lands(&mut g, |g| g.me, 5);
    g.main(g.me);
    // Not evoke, another alternative cost (CR 118.9a).
    let casts = casts_of(&mut g, hydra);
    assert_eq!(casts, [Castings::NONE, Castings::only(0)]);
    let before = g.s.player(g.me).life();
    g.pick(Opt::Cast {
        slot: hydra,
        face: FaceIx::FRONT,
        costs: casts[1],
    });
    // Nothing asks for X, and {2} and the kicker's {1} are paid.
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert_eq!(g.s.stack().last().expect("the spell").x, 0);
    assert_eq!(untapped_lands(&g), 2);
    g.pass_both();
    g.pass_both();
    assert_eq!(g.s.object(hydra).zone(), Zone::Battlefield);
    assert_eq!(g.s.player(g.me).life(), before + 3, "it was kicked");
}

#[test]
fn several_are_airbent_at_once_and_the_permission_ends_as_the_card_leaves_exile() {
    let mut g = game();
    let mine = g.give(g.me, GIANT.name, Zone::Battlefield);
    let theirs = g.give(g.them, GIANT.name, Zone::Battlefield);
    resolve(&mut g, AIRBEND_ALL.name, None);
    let players: Vec<(Slot, Seat)> =
        g.s.cast_permissions()
            .map(|p| (p.card.slot, p.terms.player))
            .collect();
    assert_eq!(players.len(), 2);
    assert!(players.contains(&(mine, g.me)) && players.contains(&(theirs, g.them)));
    assert!(g.s.cast_permissions().all(|p| p.terms.is_airbent()));

    resolve(&mut g, BOUNCE_ALL.name, None);
    assert_eq!(g.s.object(mine).zone(), Zone::Hand);
    lands(&mut g, |g| g.me, 2);
    g.main(g.me);
    assert!(!g.offers_cast(mine), "in hand it costs its mana cost again");
}

/// "Spells you cast cost {1} less to cast."
static CHEAPER: RuleChange = RuleChange::spell_costs(Players::You, Filter::Any, SpellCost::Less(1));
static DISCOUNT: CardDef = card(
    "Test Discount",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::rule_change(&CHEAPER)],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static COSTED: CardTable = CardTable::new(&[&LAND, &AIRBEND, &GIANT, &DISCOUNT]);

/// What the interface shows on the card: {2} less a reduction in force, to its owner alone.
#[test]
fn an_airbent_card_shows_its_owner_what_it_costs_now() {
    let deck: &Decklist = &[
        (24, "Test Land"),
        (4, "Test Airbend"),
        (2, "Test Giant"),
        (2, "Test Discount"),
    ];
    let mut g = Game::with(&COSTED, deck, Profile::EXACT);
    let giant = g.give(g.them, GIANT.name, Zone::Battlefield);
    let land = g.give(g.them, LAND.name, Zone::Battlefield);
    g.current();
    let shown = |g: &Game, player, slot| vellum_rules::cost_from_exile(&g.s, &g.t, player, slot);
    assert_eq!(shown(&g, g.them, giant), None, "on the battlefield");
    resolve(&mut g, AIRBEND.name, Some(giant));
    resolve(&mut g, AIRBEND.name, Some(land));
    g.current();
    let two = ManaCost::generic(2).map_generic(u64::from);
    assert_eq!(shown(&g, g.them, giant), Some(two));
    assert_eq!(shown(&g, g.me, giant), None);
    assert_eq!(shown(&g, g.them, land), None, "a land is never cast");

    g.give(g.them, DISCOUNT.name, Zone::Battlefield);
    g.current();
    let one = ManaCost::generic(1).map_generic(u64::from);
    assert_eq!(shown(&g, g.them, giant), Some(one));
}

/// An enchantment that exiles each creature as it enters and lets its controller cast them.
static KEEPER: CardDef = card(
    "Test Keeper",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[
            when_enters(&exile_linked(permanents(Filter::Types(Types::CREATURE)))),
            Ability::rule_change(&RuleChange {
                players: Players::You,
                what: Governed::CastExiledWithThis {
                    flash: false,
                    any_mana: false,
                    lands: false,
                    pay_life: false,
                },
                when: When::AsUsual,
            }),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static KEPT: CardTable = CardTable::new(&[&LAND, &KEEPER, &GIANT, &DISCOUNT]);

/// A card that the permanent that exiled it lets a player cast costs its mana cost, less a
/// reduction in force, for that player alone.
#[test]
fn a_card_cast_from_exile_for_its_mana_cost_shows_a_reduction() {
    let deck: &Decklist = &[
        (24, "Test Land"),
        (4, "Test Keeper"),
        (2, "Test Giant"),
        (2, "Test Discount"),
    ];
    let mut g = Game::with(&KEPT, deck, Profile::EXACT);
    let giant = g.give(g.them, GIANT.name, Zone::Battlefield);
    resolve(&mut g, KEEPER.name, None);
    g.pass_both();
    g.current();
    assert_eq!(g.s.object(giant).zone(), Zone::Exile);
    let shown = |g: &Game, player, slot| vellum_rules::cost_from_exile(&g.s, &g.t, player, slot);
    assert_eq!(shown(&g, g.me, giant), None, "its printed cost");

    g.give(g.me, DISCOUNT.name, Zone::Battlefield);
    g.current();
    let less = ManaCost::new(4, [2, 0, 0, 0, 0, 0]).map_generic(u64::from);
    assert_eq!(shown(&g, g.me, giant), Some(less));
    assert_eq!(shown(&g, g.them, giant), None);
}
