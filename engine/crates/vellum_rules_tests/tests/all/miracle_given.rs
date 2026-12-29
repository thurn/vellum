//! Miracle that a permanent gives nonland cards in its controller's hand, with test-only cards (see
//! CR 702.94a).

use vellum_card::prelude::{
    Ability, CardDef, Face, Filter, LayerSpec, Modification, Objects, Types, Zone, card, draw,
    gain_life, nonland, you, yours,
};
use vellum_card::{CastingOption, Castings, FaceIx, ManaCost, Players, RuleChange, SpellCost};

use super::LAND;
use super::cast::{Game, cast, index_of};
use crate::facade::card::Purpose;
use crate::facade::ids::{Seat, Slot};
use crate::facade::replacement::event::Sink;
use crate::facade::state::{TurnStep, ZoneKey};
use crate::facade::zone::Place;
use crate::facade::{
    CardTable, Choice, Decision, DecisionKind, Decklist, GameTable, Large, Opt, Profile, Replay,
    Scratch, State, Step, apply, miracle_payable, next,
};
use vellum_kernel::format::Format;

const fn free(types: Types, abilities: &'static [Ability]) -> Face {
    Face::EMPTY
        .cost(ManaCost::NONE)
        .types(types)
        .abilities(abilities)
}

/// "Nonland cards in your hand".
const NONLAND_IN_HAND: &[Filter] = &[yours(), Filter::InZone(Zone::Hand), nonland()];

const fn in_hand(modifications: &'static [Modification]) -> LayerSpec {
    LayerSpec {
        affected: Objects::Everywhere(Filter::All(NONLAND_IN_HAND)),
        condition: None,
        modifications,
    }
}

/// "Nonland cards in your hand have miracle {0}."
static GIVES_FREE: LayerSpec = in_hand(&[Modification::GrantMiracle(ManaCost::NONE)]);
static GIVER: CardDef = card(
    "Test Miracle Giver",
    &[free(
        Types::ARTIFACT,
        &[Ability::static_ability(&GIVES_FREE)],
    )],
);

/// "Nonland cards in your hand have miracle {1}."
static GIVES_FOR_ONE: LayerSpec = in_hand(&[Modification::GrantMiracle(ManaCost::generic(1))]);
static GIVER_FOR_ONE: CardDef = card(
    "Test Miracle Giver For One",
    &[free(
        Types::ARTIFACT,
        &[Ability::static_ability(&GIVES_FOR_ONE)],
    )],
);

/// A sorcery costing {6}: "You gain 5 life."
static BIG: CardDef = card(
    "Test Big Gain",
    &[Face::EMPTY
        .cost(ManaCost::generic(6))
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&gain_life(you(), 5))])],
);

/// A sorcery with no mana cost: "You gain 3 life."
static COSTLESS: CardDef = card(
    "Test Costless Gain",
    &[Face {
        types: Types::SORCERY,
        abilities: &[Ability::spell().effect(&gain_life(you(), 3))],
        has_mana_cost: false,
        ..Face::EMPTY
    }],
);

/// A sorcery costing {6}: "You gain 2 life. Miracle {1}".
static PRINTED: CardDef = card(
    "Test Printed Miracle",
    &[Face {
        cost: ManaCost::generic(6),
        types: Types::SORCERY,
        casting: &[CastingOption::Miracle(ManaCost::generic(1))],
        abilities: &[
            Ability::spell().effect(&gain_life(you(), 2)),
            Ability::miracle(),
        ],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// An instant: "Draw a card."
static QUICK_DRAW: CardDef = card(
    "Test Given Quick Draw",
    &[free(
        Types::INSTANT,
        &[Ability::spell().effect(&draw(you(), 1))],
    )],
);

/// "Spells cost {1} more to cast."
static TAX_RULE: RuleChange =
    RuleChange::spell_costs(Players::EachPlayer, Filter::Any, SpellCost::More(1));
static TAX: CardDef = card(
    "Test Given Tax",
    &[free(Types::ARTIFACT, &[Ability::rule_change(&TAX_RULE)])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &GIVER,
    &GIVER_FOR_ONE,
    &BIG,
    &COSTLESS,
    &PRINTED,
    &QUICK_DRAW,
    &TAX,
]);

const DECK: &Decklist = &[
    (30, LAND.name),
    (3, GIVER.name),
    (1, GIVER_FOR_ONE.name),
    (3, BIG.name),
    (2, COSTLESS.name),
    (2, PRINTED.name),
    (3, QUICK_DRAW.name),
    (1, TAX.name),
];

fn setup() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// `player` casts a spell that draws the card on top of their library.
fn draw_one(g: &mut Game, player: Seat) {
    let spell = g.give(player, QUICK_DRAW.name, Zone::Hand);
    g.s.board().set_priority(player);
    g.pick(cast(spell));
    g.pass_both();
}

fn asks_reveal(d: &Decision) -> bool {
    d.prompt.purpose == Purpose::Miracle
}

/// The cast of `card` for a miracle cost an effect gives, among those `d` offers.
fn given_casts(d: &Decision, card: Slot) -> Vec<Opt> {
    (0..d.len())
        .filter_map(|i| d.candidates.option(Choice::at(i)))
        .filter(|option| {
            matches!(option, Opt::Cast { slot, costs, .. }
                if *slot == card && costs.granted_keyed().is_some())
        })
        .collect()
}

/// Lets the one waiting miracle trigger resolve and casts `card` for the given cost.
fn cast_given(g: &mut Game, card: Slot) {
    g.current();
    g.pass_both();
    let offer = g.current();
    assert_eq!(offer.kind, DecisionKind::CastOffer);
    assert!(
        index_of(&offer, cast(card)).is_none(),
        "never for the mana cost"
    );
    let casts = given_casts(&offer, card);
    assert_eq!(casts.len(), 1, "{offer:?}");
    g.pick(casts[0]);
    assert_eq!(g.s.object(card).zone(), Zone::Stack);
}

#[test]
fn the_first_nonland_card_drawn_is_revealed_and_cast_for_nothing() {
    let mut g = setup();
    let (me, them) = (g.me, g.them);
    g.give(me, GIVER.name, Zone::Battlefield);
    let card = g.on_top(me, BIG.name);
    draw_one(&mut g, me);
    let question = g.current();
    assert!(asks_reveal(&question));
    assert_eq!(question.player, me);
    assert!(!g.s.knows(them, card));
    assert!(miracle_payable(&g.s, &g.t, me, card));
    g.pick(Opt::Yes);
    assert!(g.s.knows(them, card), "revealed to every player");
    cast_given(&mut g, card);
    g.pass_both();
    assert_eq!(g.s.player(me).life(), 25);
    g.s.check_invariants(&g.t).expect("kernel invariants hold");
}

#[test]
fn it_is_offered_on_another_players_turn_and_in_the_draw_step() {
    let mut g = setup();
    let (me, them) = (g.me, g.them);
    g.give(them, GIVER.name, Zone::Battlefield);
    let card = g.on_top(them, BIG.name);
    // On my turn.
    draw_one(&mut g, them);
    assert!(asks_reveal(&g.current()));
    g.pick(Opt::No);
    assert!(!g.s.knows(me, card));
    assert!(g.s.stack().is_empty() && g.s.triggers().is_empty());
    // In their own draw step.
    g.on_top(them, BIG.name);
    for _ in 0..40 {
        let d = g.decide();
        if asks_reveal(&d) {
            assert_eq!((d.player, g.s.turn().step()), (them, TurnStep::Draw));
            return;
        }
        g.choose(Choice(0));
    }
    panic!("the draw step asked nothing");
}

#[test]
fn a_land_a_second_card_and_another_players_card_are_not_offered() {
    let mut g = setup();
    let (me, them) = (g.me, g.them);
    g.give(me, GIVER.name, Zone::Battlefield);
    g.on_top(me, LAND.name);
    draw_one(&mut g, me);
    assert_eq!(g.current().kind, DecisionKind::Priority, "a land");
    let second = g.give(me, QUICK_DRAW.name, Zone::Hand);
    g.on_top(me, BIG.name);
    g.pick(cast(second));
    g.pass_both();
    assert_eq!(g.current().kind, DecisionKind::Priority, "a second card");
    g.on_top(them, BIG.name);
    draw_one(&mut g, them);
    assert_eq!(g.current().kind, DecisionKind::Priority, "their card");
}

/// The source of the effect may leave once the ability has triggered: the ability is independent of
/// its source (see CR 113.7a), and it says what its cost is.
#[test]
fn the_card_is_still_cast_for_it_once_the_giver_has_left() {
    let mut g = setup();
    let me = g.me;
    let giver = g.give(me, GIVER.name, Zone::Battlefield);
    let card = g.on_top(me, BIG.name);
    draw_one(&mut g, me);
    g.pick(Opt::Yes);
    g.current();
    g.s.move_object(&mut Sink::off(), giver, Zone::Graveyard, Place::Top)
        .unwrap();
    cast_given(&mut g, card);
    g.pass_both();
    assert_eq!(g.s.player(me).life(), 25);
}

#[test]
fn a_giver_that_has_left_or_changed_controller_gives_its_old_controller_nothing() {
    let mut g = setup();
    let (me, them) = (g.me, g.them);
    let giver = g.give(me, GIVER.name, Zone::Battlefield);
    g.s.board().set_controller(giver, them);
    g.on_top(me, BIG.name);
    draw_one(&mut g, me);
    assert_eq!(g.current().kind, DecisionKind::Priority);
    g.on_top(them, BIG.name);
    draw_one(&mut g, them);
    assert_eq!(g.current().player, them);
    assert!(asks_reveal(&g.current()));
}

/// Each giver gives the card an ability of its own, so each asks, and each trigger offers its own
/// cost.
#[test]
fn two_givers_ask_twice_and_offer_their_own_costs() {
    let mut g = setup();
    let me = g.me;
    g.give(me, GIVER.name, Zone::Battlefield);
    g.give(me, GIVER_FOR_ONE.name, Zone::Battlefield);
    let card = g.on_top(me, BIG.name);
    draw_one(&mut g, me);
    // Only the second is taken, which no land can pay for. Each question carries its own cost.
    let first = g.current();
    assert!(asks_reveal(&first));
    assert_eq!(first.prompt.count, 1);
    assert_eq!(first.prompt.cost, ManaCost::NONE);
    g.pick(Opt::No);
    let second = g.current();
    assert!(asks_reveal(&second));
    assert_eq!(second.prompt.count, 1);
    assert_eq!(second.prompt.cost, ManaCost::generic(1));
    g.pick(Opt::Yes);
    g.current();
    assert_eq!(g.s.stack().len(), 1);
    g.pass_both();
    assert!(
        given_casts(&g.current(), card).is_empty(),
        "{{1}} is not payable"
    );
    assert_eq!(g.s.object(card).zone(), Zone::Hand);

    let mut g = setup();
    g.give(me, GIVER.name, Zone::Battlefield);
    g.give(me, GIVER.name, Zone::Battlefield);
    let card = g.on_top(me, BIG.name);
    draw_one(&mut g, me);
    let first = g.current();
    assert!(asks_reveal(&first));
    assert_eq!(first.prompt.cost, ManaCost::NONE);
    g.pick(Opt::Yes);
    let second = g.current();
    assert!(asks_reveal(&second), "the second copy asks too");
    assert_eq!(second.prompt.cost, ManaCost::NONE);
    g.pick(Opt::No);
    cast_given(&mut g, card);
}

#[test]
fn a_card_that_prints_miracle_has_both() {
    let mut g = setup();
    let me = g.me;
    g.give(me, GIVER.name, Zone::Battlefield);
    let card = g.on_top(me, PRINTED.name);
    draw_one(&mut g, me);
    // Its own first, for a cost that cannot be paid, then the given one.
    let printed = g.current();
    assert!(asks_reveal(&printed));
    assert_eq!(printed.prompt.count, 1);
    assert_eq!(printed.prompt.cost, ManaCost::generic(1));
    g.pick(Opt::No);
    let given = g.current();
    assert!(asks_reveal(&given));
    assert_eq!(given.prompt.count, 1);
    assert_eq!(given.prompt.cost, ManaCost::NONE);
    assert!(miracle_payable(&g.s, &g.t, me, card));
    g.pick(Opt::Yes);
    cast_given(&mut g, card);
    g.pass_both();
    assert_eq!(g.s.player(me).life(), 22);
}

/// "Rather than its mana cost" replaces an unpayable cost too (see CR 118.6a).
#[test]
fn a_card_with_no_mana_cost_can_be_cast_for_it() {
    let mut g = setup();
    let me = g.me;
    g.give(me, GIVER.name, Zone::Battlefield);
    let card = g.on_top(me, COSTLESS.name);
    draw_one(&mut g, me);
    g.pick(Opt::Yes);
    cast_given(&mut g, card);
    g.pass_both();
    assert_eq!(g.s.player(me).life(), 23);
}

#[test]
fn a_cost_increase_applies_to_the_given_cost() {
    for (lands, payable) in [(0, false), (1, true)] {
        let mut g = setup();
        let me = g.me;
        g.give(me, GIVER.name, Zone::Battlefield);
        for _ in 0..lands {
            g.give(me, LAND.name, Zone::Battlefield);
        }
        let card = g.on_top(me, BIG.name);
        draw_one(&mut g, me);
        g.pick(Opt::Yes);
        g.current();
        g.give(me, TAX.name, Zone::Battlefield);
        g.current();
        assert_eq!(miracle_payable(&g.s, &g.t, me, card), payable);
        g.pass_both();
        assert_eq!(!given_casts(&g.current(), card).is_empty(), payable);
    }
}

/// With three players only the controller of the effect is asked.
#[test]
fn of_three_players_only_the_givers_controller_is_asked() {
    let decks = vec![DECK; 3];
    let sideboards: Vec<&Decklist> = vec![&[]; 3];
    let t = GameTable::for_seats(Format::CONSTRUCTED, &CARDS, &decks, &sideboards).unwrap();
    for drawer in [Seat::P0, Seat::P1, Seat::P2] {
        let mut s = State::<Large>::deal(&t, 5, Profile::EXACT).unwrap();
        s.board().begin_at(1, drawer, TurnStep::PrecombatMain);
        let mut x = Scratch::new();
        let find = |s: &State<Large>, player, name: &str| {
            (crate::fixture_slots(s.zone(ZoneKey::Of(player, Zone::Library))))
                .find(|&slot| s.definition_name(&t, slot) == name)
                .expect("a card of that name")
        };
        let giver = find(&s, Seat::P1, GIVER.name);
        s.board().place(giver, Zone::Battlefield).unwrap();
        let spell = find(&s, drawer, QUICK_DRAW.name);
        s.board().place(spell, Zone::Hand).unwrap();
        let top = find(&s, drawer, BIG.name);
        s.move_object(&mut Sink::off(), top, Zone::Library, Place::Top)
            .unwrap();
        s.board().set_priority(drawer);
        crate::facade::rederive(&mut s, &t).unwrap();
        let mut picks = vec![Opt::Cast {
            slot: spell,
            face: FaceIx::FRONT,
            costs: Castings::NONE,
        }];
        let mut asked = None;
        for _ in 0..12 {
            let Step::Decide(d) = next(&mut s, &t, &mut x, &mut Replay) else {
                panic!("the game ended");
            };
            if d.prompt.purpose == Purpose::Miracle {
                asked = Some(d.player);
                break;
            }
            if picks.is_empty() && s.stack().is_empty() {
                break;
            }
            let opt = picks.pop().unwrap_or(Opt::Pass);
            let at = (0..d.len())
                .map(Choice::at)
                .find(|&c| d.candidates.option(c) == Some(opt))
                .unwrap_or_else(|| panic!("{opt:?} not offered in {d:?}"));
            apply(&mut s, &t, &mut x, &mut Replay, at);
        }
        assert_eq!(asked, (drawer == Seat::P1).then_some(drawer));
    }
}
