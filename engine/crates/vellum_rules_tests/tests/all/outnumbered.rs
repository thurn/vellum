//! "Each opponent who controls more creatures than you can't cast creature spells. The same is true
//! for artifacts." and "Each opponent who controls more lands than you can't play lands."
//! ([`Players::OpponentsControllingMore`]), with test-only cards: what is counted, when the answer
//! changes, and that each opponent is compared alone (see CR 101.2, CR 305.4, CR 611.3a).

use vellum_card::prelude::*;
use vellum_kernel::format::Format;

use super::LAND;
use super::cast::{Game, cast, index_of};
use super::events::resolve_all;
use crate::facade::ids::{Seat, Slot};
use crate::facade::replacement::event::{self, Reason};
use crate::facade::state::{TurnStep, Zone};
use crate::facade::{
    CardTable, Decklist, GameTable, Large, Opt, Profile, Scratch, State, land_plays_left,
};

const FREE: Face = Face {
    has_mana_cost: true,
    ..Face::EMPTY.cost(ManaCost::NONE)
};

const fn cant_cast(types: Types) -> RuleChange {
    RuleChange {
        players: Players::OpponentsControllingMore(types),
        what: Governed::CastSpells(Filter::Types(types)),
        when: When::Never,
    }
}

/// An enchantment, so that it counts for nothing that these tests compare.
static WARD: CardDef = card(
    "Test Ward",
    &[FREE.types(Types::ENCHANTMENT).abilities(&[
        Ability::rule_change(&cant_cast(Types::CREATURE)),
        Ability::rule_change(&cant_cast(Types::ARTIFACT)),
        Ability::rule_change(&RuleChange {
            players: Players::OpponentsControllingMore(Types::LAND),
            what: Governed::PlayLands,
            when: When::Never,
        }),
    ])],
);
static BEAR: CardDef = card(
    "Test Bear",
    &[FREE.types(Types::CREATURE).power_toughness(2, 2)],
);
static RELIC: CardDef = card("Test Relic", &[FREE.types(Types::ARTIFACT)]);
static GOLEM: CardDef = card(
    "Test Golem",
    &[FREE
        .types(Types::ARTIFACT.union(Types::CREATURE))
        .power_toughness(1, 1)],
);
static SPELL: CardDef = card(
    "Test Spell",
    &[FREE
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&gain_life(you(), 1))])],
);
/// "Gain control of all creatures until end of turn."
static SEIZE: CardDef = card(
    "Test Seize",
    &[FREE
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&modify(
            permanents(creature()),
            &[Modification::Control],
            Duration::EndOfTurn,
        ))])],
);
/// "Lands are creatures in addition to their other types."
static AWAKEN: CardDef = card(
    "Test Awaken",
    &[FREE
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::Types(Types::LAND)),
            condition: None,
            modifications: &[
                Modification::AddTypes(Types::CREATURE),
                Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(1)),
            ],
        })])],
);
/// "Put a land card from your hand onto the battlefield."
static GROW: CardDef = card(
    "Test Grow",
    &[FREE
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&sequence(&[
            choose(
                you(),
                cards_in(
                    vellum_card::Zone::Hand,
                    &Players::You,
                    Filter::Types(Types::LAND),
                ),
                Prompt::new(Purpose::Choose).most(1),
            ),
            return_to_battlefield(those()),
        ]))])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &WARD, &BEAR, &RELIC, &GOLEM, &SPELL, &SEIZE, &AWAKEN, &GROW,
]);
const DECK: &Decklist = &[
    (20, LAND.name),
    (2, WARD.name),
    (8, BEAR.name),
    (4, RELIC.name),
    (4, GOLEM.name),
    (2, SPELL.name),
    (1, SEIZE.name),
    (1, AWAKEN.name),
    (1, GROW.name),
];

/// It is the opponent's main phase, and I control the ward.
fn game() -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.give(g.me, WARD.name, Zone::Battlefield);
    // To hold, so that the opponent is asked for priority and the turn does not go on.
    g.give(g.them, SPELL.name, Zone::Hand);
    g.main(g.them);
    g
}

fn plays_land(g: &mut Game, land: Slot) -> bool {
    let d = g.current();
    index_of(&d, Opt::PlayLand(land)).is_some()
}

fn dies(g: &mut Game, slot: Slot) {
    event::move_one(
        &mut g.s,
        &g.t,
        &mut g.x.events,
        slot,
        Zone::Graveyard,
        Reason::Destroy,
    )
    .unwrap();
}

#[test]
fn equal_numbers_stop_nothing_and_one_more_does_at_once() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let first = g.give(them, BEAR.name, Zone::Hand);
    assert!(g.offers_cast(first));
    // Between two casts of one turn.
    g.pick(cast(first));
    resolve_all(&g.t, &mut g.s, &mut g.x);
    let second = g.give(them, BEAR.name, Zone::Hand);
    let spell = g.give(them, GROW.name, Zone::Hand);
    g.main(them);
    assert!(!g.offers_cast(second));
    assert!(g.offers_cast(spell), "it is no creature spell");
    let mine = g.give(me, BEAR.name, Zone::Battlefield);
    assert!(g.offers_cast(second), "one creature each");
    dies(&mut g, mine);
    assert!(!g.offers_cast(second));
    dies(&mut g, first);
    assert!(g.offers_cast(second));
}

#[test]
fn its_controller_is_never_stopped() {
    let mut g = game();
    let me = g.me;
    g.give(me, BEAR.name, Zone::Battlefield);
    let bear = g.give(me, BEAR.name, Zone::Hand);
    g.main(me);
    assert!(g.offers_cast(bear));
}

#[test]
fn an_artifact_creature_counts_for_both_and_either_rule_stops_one() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let [bear, relic, golem] =
        [&BEAR, &RELIC, &GOLEM].map(|card| g.give(them, card.name, Zone::Hand));
    g.give(them, GOLEM.name, Zone::Battlefield);
    assert!(!g.offers_cast(bear) && !g.offers_cast(relic) && !g.offers_cast(golem));
    // Now only artifacts are more.
    let mine = g.give(me, BEAR.name, Zone::Battlefield);
    assert!(g.offers_cast(bear) && !g.offers_cast(relic) && !g.offers_cast(golem));
    // Now only creatures are.
    dies(&mut g, mine);
    g.give(me, RELIC.name, Zone::Battlefield);
    assert!(!g.offers_cast(bear) && g.offers_cast(relic) && !g.offers_cast(golem));
}

/// The layers settle control and types and the rules of the ward in one pass.
#[test]
fn control_and_types_that_the_layers_change_count() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let bear = g.give(them, BEAR.name, Zone::Hand);
    g.give(me, BEAR.name, Zone::Battlefield);
    assert!(g.offers_cast(bear));
    let seize = g.give(them, SEIZE.name, Zone::Hand);
    g.pick(cast(seize));
    resolve_all(&g.t, &mut g.s, &mut g.x);
    assert!(!g.offers_cast(bear), "they control my creature");

    let mut g = game();
    let bear = g.give(g.them, BEAR.name, Zone::Hand);
    g.give(g.them, LAND.name, Zone::Battlefield);
    assert!(g.offers_cast(bear));
    g.give(g.me, AWAKEN.name, Zone::Battlefield);
    assert!(!g.offers_cast(bear), "their land is a creature");
}

#[test]
fn more_lands_stop_a_land_play_but_not_a_land_put_onto_the_battlefield() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let land = g.give(them, LAND.name, Zone::Hand);
    assert!(plays_land(&mut g, land));
    g.give(them, LAND.name, Zone::Battlefield);
    assert!(!plays_land(&mut g, land));
    assert_eq!(land_plays_left(&g.s, &g.t, them), 0);
    g.give(me, LAND.name, Zone::Battlefield);
    assert!(plays_land(&mut g, land));
    g.give(them, LAND.name, Zone::Battlefield);
    let grow = g.give(them, GROW.name, Zone::Hand);
    g.pick(cast(grow));
    resolve_all(&g.t, &mut g.s, &mut g.x);
    assert!(g.s.object(land).on_battlefield());
}

/// Each ward compares with its own controller, so with one creature more it is only the player
/// with the creature who is stopped.
#[test]
fn two_wards_compare_with_their_own_controllers() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    g.give(them, WARD.name, Zone::Battlefield);
    g.give(them, BEAR.name, Zone::Battlefield);
    let theirs = g.give(them, BEAR.name, Zone::Hand);
    let mine = g.give(me, BEAR.name, Zone::Hand);
    assert!(!g.offers_cast(theirs));
    g.main(me);
    assert!(g.offers_cast(mine));
}

#[test]
fn of_two_opponents_only_the_one_with_more_is_stopped() {
    let decks = [DECK; 3];
    let sideboards: [&Decklist; 3] = [&[]; 3];
    let t = GameTable::for_seats(Format::CONSTRUCTED, &CARDS, &decks, &sideboards).unwrap();
    let mut s = State::<Large>::deal(&t, 3, Profile::EXACT).unwrap();
    s.board().begin_at(1, Seat::P0, TurnStep::PrecombatMain);
    let seats: Vec<Seat> = s.players().in_seat_order().collect();
    let put = |s: &mut State<Large>, owner: Seat, card: &CardDef| {
        let slot = (s.library(owner).iter().copied())
            .find(|&slot| s.definition_name(&t, slot) == card.name)
            .expect("a card of that name");
        s.board().place(slot, Zone::Battlefield).unwrap();
        slot
    };
    put(&mut s, seats[0], &WARD);
    put(&mut s, seats[0], &LAND);
    put(&mut s, seats[1], &LAND);
    // Together the two opponents have more than one land, but the first has one alone.
    put(&mut s, seats[2], &LAND);
    put(&mut s, seats[2], &LAND);
    let mut x = Scratch::<Large>::recording();
    crate::facade::continuous::layers::refresh(&mut s, &t, &mut x.events).unwrap();
    let left = seats.iter().map(|&p| land_plays_left(&s, &t, p));
    assert_eq!(left.collect::<Vec<_>>(), [1, 1, 0]);
}
