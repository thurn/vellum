//! "{T}, Sacrifice a Forest: Choose a player. That player adds {G}{G}{G}.", as Valleymaker
//! says. It could add mana, has no target and is no loyalty ability, so it is a mana ability
//! (CR 605.1a) and doesn't use the stack (CR 605.3b), though the mana may go to another player.
//! A payment never uses it: its controller activates it first, then spends the mana.

use vellum_card::effect::build::{choose_value, sequence, you};
use vellum_card::{ChosenKind, Effect, ManaChange, Players, Subtype, Subtypes};
use vellum_kernel::format::Format;

use super::cast::{Game, index_of};
use crate::facade::card::{
    Ability, AbilityIx, CardDef, Cost, CostPart, Face, ManaColor, ManaSet, ObjectAbility, Purpose,
    Types,
};
use crate::facade::filter::Filter;
use crate::facade::state::{TurnStep, Zone, ZoneKey};
use crate::facade::zone::Place;
use crate::facade::{
    CardTable, Choice, DecisionKind, GameTable, Large, Opt, Profile, Replay, Scratch, Seat, State,
    Step, apply, next,
};

static GIVE_GREEN: Effect = sequence(&[
    choose_value(you(), ChosenKind::Player),
    Effect::AddManaOfKind {
        player: Players::Chosen,
        kind: ManaColor::Green,
        amount: vellum_card::Amount::Fixed(3),
        spent_only: None,
    },
]);

static MAKER: CardDef = vellum_card::definition::card(
    "Test Maker",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::CREATURE)
        .power_toughness(1, 1)
        .abilities(&[Ability::mana_for_chosen_player(
            Cost::of_parts(&[
                CostPart::TAP,
                CostPart::sacrifice(Filter::Subtype(Subtype::Forest)),
            ]),
            ManaSet::of(ManaColor::Green, 3),
            &GIVE_GREEN,
        )])],
);

static FOREST: CardDef = vellum_card::definition::card(
    "Test Forest",
    &[Face::EMPTY
        .types(Types::LAND)
        .subtypes(Subtypes::of(&[Subtype::Forest]))],
);

/// A creature for {G}{G}{G}.
static BRUTE: CardDef = vellum_card::definition::card(
    "Test Brute",
    &[Face::EMPTY
        .cost(vellum_card::mana("{G}{G}{G}"))
        .types(Types::CREATURE)
        .power_toughness(3, 3)],
);

/// "If you tap a permanent for mana, it produces twice as much of that mana instead."
static DOUBLER: CardDef = vellum_card::definition::card(
    "Test Doubler",
    &[Face::EMPTY
        .cost(vellum_card::ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::mana_change(&ManaChange::Multiplies {
            tapped: Filter::Any,
            by: 2,
        })])],
);

static CARDS: CardTable = CardTable::new(&[&MAKER, &FOREST, &BRUTE, &DOUBLER]);
const DECK: &[(u8, &str)] = &[
    (4, "Test Maker"),
    (28, "Test Forest"),
    (4, "Test Brute"),
    (4, "Test Doubler"),
];

fn activate(slot: crate::facade::ids::Slot) -> Opt {
    Opt::Activate {
        slot,
        ability: ObjectAbility::Own(AbilityIx::new(0)),
    }
}

/// A two-player game in my main phase with a Maker and a Forest of mine on the battlefield.
fn game() -> (Game, crate::facade::ids::Slot, crate::facade::ids::Slot) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let maker = g.give(g.me, MAKER.name, Zone::Battlefield);
    let forest = g.give(g.me, FOREST.name, Zone::Battlefield);
    (g, maker, forest)
}

fn green(g: &Game, player: Seat) -> bool {
    g.s.player(player).mana()[ManaColor::Green] > 0
}

fn offers_ability(g: &mut Game, slot: crate::facade::ids::Slot) -> bool {
    let d = g.current();
    d.kind == DecisionKind::Priority && index_of(&d, activate(slot)).is_some()
}

/// The player is chosen as the ability resolves, at once: nothing is ever on the stack, so
/// nobody can respond to it.
#[test]
fn the_chosen_player_gets_the_mana_and_nothing_uses_the_stack() {
    for to_me in [true, false] {
        let (mut g, maker, forest) = game();
        let (me, them) = (g.me, g.them);
        g.pick(activate(maker));
        let d = g.current();
        assert_eq!(
            (d.kind, d.prompt.purpose, d.player),
            (DecisionKind::ChooseObject, Purpose::ChoosePlayer, me)
        );
        assert!(g.s.stack().is_empty());
        let (chosen, other) = if to_me { (me, them) } else { (them, me) };
        g.pick(Opt::Player(chosen));
        assert!(g.s.stack().is_empty());
        assert_eq!(g.s.object(forest).zone(), Zone::Graveyard);
        assert_eq!(g.s.player(chosen).mana()[ManaColor::Green], 3);
        assert!(!green(&g, other));
    }
}

#[test]
fn it_needs_a_forest_and_a_creature_that_can_tap() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let maker = g.give(g.me, MAKER.name, Zone::Battlefield);
    assert!(!offers_ability(&mut g, maker), "no Forest");
    g.give(g.me, FOREST.name, Zone::Battlefield);
    assert!(offers_ability(&mut g, maker));
    // CR 302.6: a creature with summoning sickness can't pay {T}.
    g.s.board().set_sick(maker, true);
    assert!(!offers_ability(&mut g, maker), "summoning sickness");
}

#[test]
fn a_payment_never_activates_it() {
    let (mut g, maker, _) = game();
    let me = g.me;
    let brute = g.give(me, BRUTE.name, Zone::Hand);
    assert!(!g.offers_cast(brute));
    g.pick(activate(maker));
    g.pick(Opt::Player(me));
    assert!(g.offers_cast(brute), "the mana floats and pays for it");
}

/// A doubler reads who tapped the permanent, not who gets the mana.
#[test]
fn a_doubler_of_the_one_who_tapped_gives_the_chosen_player_six() {
    for mine in [true, false] {
        let (mut g, maker, _) = game();
        let them = g.them;
        let owner = if mine { g.me } else { them };
        g.give(owner, DOUBLER.name, Zone::Battlefield);
        g.pick(activate(maker));
        g.pick(Opt::Player(them));
        let expected = if mine { 6 } else { 3 };
        assert_eq!(g.s.player(them).mana()[ManaColor::Green], expected);
    }
}

/// With three players each of them can be chosen, the activator first and then in turn order.
#[test]
fn each_of_three_players_can_be_chosen() {
    type Decision = crate::facade::Decision<Large>;
    fn decide(t: &GameTable, s: &mut State<Large>, x: &mut Scratch<Large>) -> Decision {
        match next(s, t, x, &mut Replay) {
            Step::Decide(d) => d,
            Step::Over(o) => panic!("the game ended: {o:?}"),
        }
    }
    for pick in 0..3 {
        let decks = vec![DECK; 3];
        let sideboards: Vec<&[(u8, &str)]> = vec![&[]; 3];
        let t = GameTable::for_seats(Format::CONSTRUCTED, &CARDS, &decks, &sideboards).unwrap();
        let mut s = State::<Large>::deal(&t, 5, Profile::EXACT).unwrap();
        let p = Seat::P0;
        s.board().begin_at(1, p, TurnStep::PrecombatMain);
        let [maker, _forest] = [MAKER.name, FOREST.name].map(|name| {
            let slot = crate::fixture_slots(s.zone(ZoneKey::Of(p, Zone::Library)))
                .chain(crate::fixture_slots(s.zone(ZoneKey::Of(p, Zone::Hand))))
                .find(|&slot| s.definition_name(&t, slot) == name)
                .unwrap();
            s.move_object(
                &mut crate::facade::replacement::event::Sink::off(),
                slot,
                Zone::Battlefield,
                Place::Top,
            )
            .unwrap();
            s.board().set_sick(slot, false);
            slot
        });
        crate::facade::rederive(&mut s, &t).unwrap();
        let mut x = Scratch::recording();
        let d = decide(&t, &mut s, &mut x);
        let ability = (0..d.len() as u16)
            .map(Choice)
            .find(|&c| {
                matches!(d.candidates.option(c), Some(Opt::Activate { slot, .. }) if slot == maker)
            })
            .expect("the ability is offered");
        apply(&mut s, &t, &mut x, &mut Replay, ability);
        let d = decide(&t, &mut s, &mut x);
        assert_eq!(d.prompt.purpose, Purpose::ChoosePlayer);
        let order: Vec<Seat> = s.players_in_turn_order_from(p, s.players()).collect();
        let offered: Vec<_> = (0..d.len() as u16)
            .map(|i| d.candidates.option(Choice(i)))
            .collect();
        let expected: Vec<_> = order.iter().map(|&seat| Some(Opt::Player(seat))).collect();
        assert_eq!(offered, expected);
        apply(&mut s, &t, &mut x, &mut Replay, Choice(pick));
        assert!(s.stack().is_empty());
        for (i, &seat) in order.iter().enumerate() {
            let green = if i == usize::from(pick) { 3 } else { 0 };
            assert_eq!(s.player(seat).mana()[ManaColor::Green], green);
        }
    }
}
