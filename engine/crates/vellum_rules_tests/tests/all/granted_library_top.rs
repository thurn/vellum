//! "If this permanent would be put into a graveyard, you may put it on top of its owner's library
//! instead" ([`Replacement::THIS_PUT_INTO_GRAVEYARD_MAY_TOP`]), granted to permanents by another
//! object: what its controller is asked, and where the permanent goes.

use vellum_card::prelude::{
    Ability, CardDef, Cost, CostPart, Duration, Effect, Face, Filter, LayerSpec, ManaCost,
    Modification, Objects, Replacement, Supertypes, Types, Zone, card, create_tokens, creature,
    destroy, gain_life, modify, permanents, you,
};

use super::LAND;
use super::cast::{Game, cast};
use super::events::with_game;
use crate::facade::card::{ObjectAbility, Purpose};
use crate::facade::continuous;
use crate::facade::ids::{Seat, Slot};
use crate::facade::state::{CounterKind, Duration as Lasts};
use crate::facade::table::Capability;
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Profile};

const CREATURES: Objects = permanents(Filter::Types(Types::CREATURE));

/// "All creatures have 'If this permanent would be put into a graveyard, you may put it on top of
/// its owner's library instead.'"
static NEST: CardDef = card(
    "Test Nest",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .power_toughness(3, 3)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: CREATURES,
            condition: None,
            modifications: &[Modification::grant(0)],
        })])
        .grants(&[Ability::replacing(
            &Replacement::THIS_PUT_INTO_GRAVEYARD_MAY_TOP,
        )])],
);
/// "If a card or token would be put into a graveyard from anywhere, exile it instead."
static REST: CardDef = card(
    "Test Rest",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::replacing(&Replacement::put_into(
            &Filter::Any,
            Zone::Graveyard,
            Zone::Exile,
        ))])],
);
static BEAR: CardDef = card(
    "Test Bear",
    &[Face::EMPTY.types(Types::CREATURE).power_toughness(2, 2)],
);
static KING: CardDef = card(
    "Test King",
    &[Face::EMPTY
        .types(Types::CREATURE)
        .supertypes(Supertypes::LEGENDARY)
        .power_toughness(2, 2)],
);
static TOKEN: CardDef = card(
    "Test Token",
    &[Face::EMPTY.types(Types::CREATURE).power_toughness(1, 1)],
);
/// Free sorcery: "Create a token."
static MAKE: CardDef = card(
    "Test Make",
    &[FREE_SORCERY.abilities(&[Ability::spell().effect(&create_tokens(you(), &TOKEN, 1))])],
)
.creating(&[&TOKEN]);
/// Free sorcery: "Destroy all creatures."
static WRATH: CardDef = card(
    "Test Wrath",
    &[FREE_SORCERY.abilities(&[Ability::spell().effect(&destroy(permanents(creature())))])],
);
/// Free sorcery: "All creatures get -3/-3 until end of turn."
static SHRINK: CardDef = card(
    "Test Shrink",
    &[FREE_SORCERY.abilities(&[Ability::spell().effect(&modify(
        CREATURES,
        &[Modification::ModifyPt(-3, -3)],
        Duration::EndOfTurn,
    ))])],
);
/// Free sorcery: "All creatures lose all abilities until end of turn."
static HUSH: CardDef = card(
    "Test Hush",
    &[FREE_SORCERY.abilities(&[Ability::spell().effect(&modify(
        CREATURES,
        &[Modification::LoseAllAbilities],
        Duration::EndOfTurn,
    ))])],
);
static SACRIFICED: CostPart = CostPart::sacrifice(Filter::Types(Types::CREATURE));
static GAIN: Effect = gain_life(you(), 1);
/// "Sacrifice a creature: You gain 1 life."
static ALTAR: CardDef = card(
    "Test Altar",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::activated(Cost::part(&SACRIFICED)).effect(&GAIN)])],
);
const FREE_SORCERY: Face = Face::EMPTY.cost(ManaCost::NONE).types(Types::SORCERY);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &NEST, &REST, &BEAR, &KING, &TOKEN, &MAKE, &WRATH, &SHRINK, &HUSH, &ALTAR,
]);
const DECK: &Decklist = &[
    (23, LAND.name),
    (3, NEST.name),
    (1, REST.name),
    (4, BEAR.name),
    (2, KING.name),
    (1, MAKE.name),
    (2, WRATH.name),
    (1, SHRINK.name),
    (1, HUSH.name),
    (1, ALTAR.name),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// Casts the free sorcery `name` and has it resolve.
fn casts(g: &mut Game, name: &str) {
    let spell = g.give(g.me, name, Zone::Hand);
    g.pick(cast(spell));
    g.pass_both();
}

/// The open question must be whether `player` puts the permanent in `slot` on top of a library.
fn asked(g: &mut Game, player: Seat, slot: Slot) {
    let d = g.current();
    assert_eq!((d.kind, d.player), (DecisionKind::YesNo, player), "{d:?}");
    assert_eq!(d.prompt.purpose, Purpose::Move);
    assert_eq!(d.about.sole(), Some(slot), "{d:?}");
}

/// The names of the top `n` cards of `player`'s library, from the top.
fn top(g: &Game, player: Seat, n: usize) -> Vec<&'static str> {
    (g.s.library_cards_from_top(player).take(n))
        .map(|slot| g.s.card_def(&g.t, slot).unwrap().name)
        .collect()
}

fn in_graveyard(g: &Game, player: Seat) -> u32 {
    let key = crate::facade::state::ZoneKey::Of(player, Zone::Graveyard);
    g.s.zone(key).count()
}

#[test]
fn each_controller_decides_in_turn_order_and_the_owner_arranges_theirs() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let theirs = g.give(them, BEAR.name, Zone::Battlefield);
    let nest = g.give(me, NEST.name, Zone::Battlefield);
    let mine = g.give(me, BEAR.name, Zone::Battlefield);
    casts(&mut g, WRATH.name);
    // The player whose turn it is first, though the other's creature is older.
    for slot in [nest, mine] {
        asked(&mut g, me, slot);
        g.pick(Opt::Yes);
    }
    asked(&mut g, them, theirs);
    g.pick(Opt::No);
    // The lowest is chosen first.
    assert_eq!(g.current().prompt.purpose, Purpose::PileOrder);
    g.pick_object(nest);
    assert_eq!(top(&g, me, 2), [BEAR.name, NEST.name]);
    assert_eq!(in_graveyard(&g, me), 1, "only the spell");
    assert_eq!(in_graveyard(&g, them), 1);
}

#[test]
fn a_creature_with_no_toughness_left_asks_too() {
    let mut g = game();
    let me = g.me;
    let nest = g.give(me, NEST.name, Zone::Battlefield);
    casts(&mut g, SHRINK.name);
    g.decide();
    asked(&mut g, me, nest);
    g.pick(Opt::Yes);
    assert_eq!(top(&g, me, 1), [NEST.name]);
}

/// Two of the ability on one creature do the same, so its controller is asked once.
#[test]
fn two_instances_ask_once() {
    let mut g = game();
    let me = g.me;
    let nests = [(); 2].map(|()| g.give(me, NEST.name, Zone::Battlefield));
    casts(&mut g, WRATH.name);
    for nest in nests {
        asked(&mut g, me, nest);
        g.pick(Opt::No);
    }
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert_eq!(in_graveyard(&g, me), 3);
}

/// See CR 616.1: the controller chooses between the two effects, and neither applies after the
/// other has.
#[test]
fn an_effect_that_exiles_it_competes() {
    for to_library in [true, false] {
        let mut g = game();
        let me = g.me;
        let rest = g.give(g.them, REST.name, Zone::Battlefield);
        let nest = g.give(me, NEST.name, Zone::Battlefield);
        casts(&mut g, WRATH.name);
        let d = g.current();
        assert_eq!((d.kind, d.player), (DecisionKind::ChooseObject, me));
        g.pick(Opt::Object(if to_library { nest } else { rest }));
        assert_eq!(g.current().kind, DecisionKind::Priority);
        let to = if to_library {
            Zone::Library
        } else {
            Zone::Exile
        };
        assert_eq!(g.s.object(nest).zone(), to);
    }
}

/// Its controller decides, and it goes to its owner's library.
#[test]
fn a_stolen_creature_goes_to_its_owners_library() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let nest = g.give(me, NEST.name, Zone::Battlefield);
    let kept = g.give(them, KING.name, Zone::Battlefield);
    let theirs = g.give(them, BEAR.name, Zone::Battlefield);
    g.current();
    let stolen = g.s.object_ref(theirs);
    with_game(&g.t, &mut g.s, &mut g.x, nest, |game, resolution| {
        let stolen = game.state().permanent(stolen).unwrap();
        continuous::gain_control(game, resolution, stolen, Lasts::Indefinite).unwrap();
    });
    casts(&mut g, WRATH.name);
    // Mine to decide, so before the creature its owner still controls (see CR 101.4).
    for slot in [nest, theirs] {
        asked(&mut g, me, slot);
        g.pick(Opt::Yes);
    }
    asked(&mut g, them, kept);
    g.pick(Opt::No);
    assert_eq!(top(&g, me, 1), [NEST.name]);
    assert_eq!(top(&g, them, 1), [BEAR.name]);
}

#[test]
fn a_creature_that_lost_its_abilities_dies() {
    let mut g = game();
    let me = g.me;
    g.give(me, NEST.name, Zone::Battlefield);
    casts(&mut g, HUSH.name);
    casts(&mut g, WRATH.name);
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert_eq!(in_graveyard(&g, me), 3);
}

/// See CR 111.7: a token in a library ceases to exist.
#[test]
fn a_token_put_there_is_gone() {
    let mut g = game();
    let me = g.me;
    casts(&mut g, MAKE.name);
    let token = *g.s.battlefield().last().unwrap();
    let nest = g.give(me, NEST.name, Zone::Battlefield);
    let library = g.s.library(me).len();
    casts(&mut g, WRATH.name);
    asked(&mut g, me, token);
    g.pick(Opt::Yes);
    asked(&mut g, me, nest);
    g.pick(Opt::Yes);
    // No order is asked for a card and a token.
    assert_eq!(g.decide().kind, DecisionKind::Priority);
    assert_eq!(
        g.s.library(me).len(),
        library,
        "the Wrath left it and the Nest joined it"
    );
}

/// A sacrifice puts the permanent into a graveyard as destroying it does, here to pay a cost.
#[test]
fn a_creature_sacrificed_for_a_cost_asks() {
    let mut g = game();
    let me = g.me;
    let altar = g.give(me, ALTAR.name, Zone::Battlefield);
    let nest = g.give(me, NEST.name, Zone::Battlefield);
    g.current();
    g.pick(Opt::Activate {
        slot: altar,
        ability: ObjectAbility::own(0),
    });
    while g.current().kind == DecisionKind::ChooseObject {
        g.pick_object(nest);
    }
    asked(&mut g, me, nest);
    g.pick(Opt::No);
    assert_eq!(in_graveyard(&g, me), 1);
}

/// See CR 704.5j: the one not kept is put into its owner's graveyard, which this replaces.
#[test]
fn the_legend_rule_asks() {
    let mut g = game();
    let me = g.me;
    g.give(me, NEST.name, Zone::Battlefield);
    let kings = [(); 2].map(|()| g.give(me, KING.name, Zone::Battlefield));
    // Two that are the same would leave nothing to choose.
    g.s.board()
        .set_counters(kings[1], CounterKind::PlusOne, 1)
        .unwrap();
    let d = g.decide();
    assert_eq!(d.prompt.purpose, Purpose::LegendRule, "{d:?}");
    g.pick_object(kings[1]);
    asked(&mut g, me, kings[0]);
    g.pick(Opt::No);
    assert_eq!(in_graveyard(&g, me), 1);
}

#[test]
fn a_game_without_the_ability_reads_no_grant_for_it() {
    const PLAIN: &Decklist = &[(40, LAND.name), (4, BEAR.name)];
    assert!(game().t.can(Capability::MayDieOntoLibrary));
    let without = Game::with(&CARDS, PLAIN, Profile::EXACT);
    assert!(!without.t.can(Capability::MayDieOntoLibrary));
}
