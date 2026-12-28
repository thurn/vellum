//! "{T}, Sacrifice a Forest: Choose a player. That player adds {G}{G}{G}.", as Valleymaker
//! says. It could add mana, has no target and is no loyalty ability, so it is a mana ability
//! (CR 605.1a) and doesn't use the stack (CR 605.3b), though the mana may go to another player.
//! A payment uses it only where the payer says so (CR 605.3a).
//!
//! "{T}: Choose a player. That player adds one mana of any color they choose.", as Spectral
//! Searchlight says, works the same way, with nothing for its cost to take.

use vellum_card::ManaGain;
use vellum_card::effect::build::{choose_value, sequence, you};
use vellum_card::{ChosenKind, Effect, ManaChange, Players, Subtype, Subtypes};
use vellum_kernel::format::Format;

use super::cast::{Game, cast, index_of};
use super::mana_stacks::token_stack;
use crate::facade::card::{
    Ability, AbilityIx, CardDef, Cost, CostPart, Face, ManaColor, ManaSet, ObjectAbility, Purpose,
    Types,
};
use crate::facade::filter::Filter;
use crate::facade::ids::SlotId as _;
use crate::facade::profile::{Payment, Stops};
use crate::facade::state::{TurnStep, Zone, ZoneKey};
use crate::facade::zone::Place;
use crate::facade::{
    CardTable, Choice, Decision, DecisionKind, GameTable, Large, Opt, Profile, Replay, Scratch,
    Seat, State, Step, apply, next,
};

static GIVE_GREEN: Effect = sequence(&[
    choose_value(you(), ChosenKind::Player),
    Effect::Mana(ManaGain::OfKind {
        player: Players::Chosen,
        kind: ManaColor::Green,
        amount: vellum_card::Amount::Fixed(3),
        spent_only: None,
    }),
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

/// "{T}: Choose a player. That player adds one mana of any color they choose."
static LIGHT: CardDef = vellum_card::definition::card(
    "Test Light",
    &[Face::EMPTY.types(Types::ARTIFACT).abilities(&[
        Ability::mana_of_any_color_for_chosen_player(Cost::of_parts(&[CostPart::TAP])),
    ])],
);

/// A creature for {G}.
static ELF: CardDef = vellum_card::definition::card(
    "Test Elf",
    &[Face::EMPTY
        .cost(vellum_card::mana("{G}"))
        .types(Types::CREATURE)
        .power_toughness(1, 1)],
);

/// A creature for {2}.
static MYR: CardDef = vellum_card::definition::card(
    "Test Myr",
    &[Face::EMPTY
        .cost(vellum_card::mana("{2}"))
        .types(Types::ARTIFACT.union(Types::CREATURE))
        .power_toughness(2, 2)],
);

/// "{T}: Add {G}."
static GROVE: CardDef = vellum_card::definition::card(
    "Test Grove",
    &[Face::EMPTY
        .types(Types::LAND)
        .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))])],
);

static LIGHT_CARDS: CardTable = CardTable::new(&[&LIGHT, &FOREST, &ELF, &MYR, &GROVE, &DOUBLER]);
const LIGHT_DECK: &[(u8, &str)] = &[
    (4, "Test Light"),
    (20, "Test Forest"),
    (4, "Test Elf"),
    (4, "Test Myr"),
    (4, "Test Grove"),
    (4, "Test Doubler"),
];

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
fn mana_floated_before_a_spell_is_cast_pays_for_it() {
    let (mut g, maker, _) = game();
    let me = g.me;
    let brute = g.give(me, BRUTE.name, Zone::Hand);
    g.pick(activate(maker));
    g.pick(Opt::Player(me));
    assert!(g.offers_cast(brute));
}

/// Every way to pay but [`Payment::Manual`], by the settings of the player.
fn planned() -> [Profile; 3] {
    let with = |payment, stops| Profile {
        payment,
        stops,
        ..Profile::EXACT
    };
    [
        with(Payment::KeepMostPayable, Stops::Exact),
        with(Payment::KeepMostPayable, Stops::Smart),
        with(Payment::Greedy, Stops::Exact),
    ]
}

/// Answers the open decision with `opt` and returns the next one that the engine asks. A question
/// that it answers silently is not seen, and one with a single answer that it asks is. A spell
/// paid for may have resolved by then.
fn answer(g: &mut Game, opt: Opt) -> Decision {
    let d = g.decide();
    let c = index_of(&d, opt).unwrap_or_else(|| panic!("{opt:?} not offered in {d:?}"));
    apply(&mut g.s, &g.t, &mut g.x, &mut Replay, c);
    g.decide()
}

fn options(d: &Decision) -> Vec<Opt> {
    (0..d.len() as u16)
        .filter_map(|i| d.candidates.option(Choice(i)))
        .collect()
}

/// The lone way to pay for the spell is offered and still asked about, whatever the settings. The
/// payer needs the mana, so nobody else can be chosen for it.
#[test]
fn a_payment_that_needs_the_mana_asks_before_it_activates_the_ability() {
    for profile in planned() {
        let (mut g, maker, forest) = game();
        g.s.set_profile(profile);
        let brute = g.give(g.me, BRUTE.name, Zone::Hand);
        assert!(g.offers_cast(brute));
        // The Forest may be tapped for its own mana before it is sacrificed.
        let d = answer(&mut g, cast(brute));
        assert_eq!(d.kind, DecisionKind::PaymentPlan, "{profile:?}");
        assert!(options(&d).contains(&activate(maker)));
        assert_eq!(g.s.object(forest).zone(), Zone::Battlefield);
        let d = answer(&mut g, activate(maker));
        assert_eq!(d.kind, DecisionKind::Priority, "{profile:?}");
        assert_eq!(g.s.object(forest).zone(), Zone::Graveyard);
        assert_ne!(g.s.object(brute).zone(), Zone::Hand);
    }
}

fn light_game(profile: Profile) -> (Game, crate::facade::ids::Slot) {
    let mut g = Game::with(&LIGHT_CARDS, LIGHT_DECK, Profile::EXACT);
    let light = g.give(g.me, LIGHT.name, Zone::Battlefield);
    g.s.set_profile(profile);
    (g, light)
}

#[test]
fn a_bare_tap_for_a_chosen_player_pays_only_where_the_payer_says_so() {
    let manual = Profile {
        payment: Payment::Manual,
        ..Profile::EXACT
    };
    for profile in planned().into_iter().chain([manual]) {
        let (mut g, light) = light_game(profile);
        let elf = g.give(g.me, ELF.name, Zone::Hand);
        assert!(g.offers_cast(elf), "{profile:?}");
        let d = answer(&mut g, cast(elf));
        assert_eq!(options(&d), [activate(light)], "{profile:?}");
        assert!(!g.s.object(light).is_tapped());
        // The payer needs {G}: they are the only player and it is the only color.
        let d = answer(&mut g, activate(light));
        assert_eq!(d.kind, DecisionKind::Priority, "{profile:?}");
        assert_ne!(g.s.object(elf).zone(), Zone::Hand);
        assert_eq!(g.s.player(g.me).mana().amounts(), [0; 6]);
    }
}

/// With lands that pay for the spell, a plan is offered beside the ability, and a greedy payment
/// takes the plan.
#[test]
fn a_payment_that_does_not_need_the_mana_may_give_it_away() {
    let (mut g, light) = light_game(Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let elf = g.give(me, ELF.name, Zone::Hand);
    let grove = g.give(me, GROVE.name, Zone::Battlefield);
    g.pick(cast(elf));
    assert_eq!(options(&g.current()), [Opt::Plan(0), activate(light)]);
    g.pick(activate(light));
    let d = g.current();
    assert_eq!((d.prompt.purpose, d.player), (Purpose::ChoosePlayer, me));
    assert_eq!(options(&d), [Opt::Player(me), Opt::Player(them)]);
    g.pick(Opt::Player(them));
    let d = g.current();
    assert_eq!((d.prompt.purpose, d.player), (Purpose::ManaColor, them));
    assert_eq!(d.len(), 5, "their color is nothing to the payment");
    g.choose(Choice(0));
    assert_eq!(g.s.player(them).mana()[ManaColor::White], 1);
    g.current();
    assert!(g.s.object(grove).is_tapped());
    assert_eq!(g.s.object(elf).zone(), Zone::Stack);

    let (mut g, light) = light_game(Profile {
        payment: Payment::Greedy,
        ..Profile::EXACT
    });
    let elf = g.give(g.me, ELF.name, Zone::Hand);
    g.give(g.me, GROVE.name, Zone::Battlefield);
    g.pick(cast(elf));
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert!(!g.s.object(light).is_tapped());
}

/// Two of them pay {2}: each asks its color, as each color pays generic mana, but never for
/// another player, who can't have the mana the payer needs.
#[test]
fn two_of_them_pay_two_generic_mana() {
    let (mut g, _) = light_game(Profile::EXACT);
    let me = g.me;
    let myr = g.give(me, MYR.name, Zone::Hand);
    assert!(!g.offers_cast(myr), "one mana is too few");
    g.give(me, LIGHT.name, Zone::Battlefield);
    assert!(g.offers_cast(myr));
    let mut d = answer(&mut g, cast(myr));
    for _ in 0..2 {
        assert_eq!(d.kind, DecisionKind::PaymentPlan);
        let ability = options(&d)[0];
        let d2 = answer(&mut g, ability);
        assert_eq!((d2.prompt.purpose, d2.player), (Purpose::ManaColor, me));
        d = answer(&mut g, options(&d2)[0]);
    }
    // The mana that floats still pays by a plan.
    if d.kind == DecisionKind::PaymentPlan {
        answer(&mut g, Opt::Plan(0));
    }
    assert_ne!(g.s.object(myr).zone(), Zone::Hand);
}

/// A doubler makes two mana of the color that the chosen player picks, at priority and in a payment.
#[test]
fn a_doubler_makes_two_mana_of_the_chosen_color() {
    let (mut g, light) = light_game(Profile::EXACT);
    let (me, them) = (g.me, g.them);
    g.give(me, DOUBLER.name, Zone::Battlefield);
    let myr = g.give(me, MYR.name, Zone::Hand);
    assert!(g.offers_cast(myr));
    g.pick(activate(light));
    g.pick(Opt::Player(them));
    let d = g.current();
    assert_eq!((d.prompt.purpose, d.player), (Purpose::ManaColor, them));
    g.choose(Choice(4));
    assert_eq!(g.s.player(them).mana()[ManaColor::Green], 2);

    let (mut g, light) = light_game(Profile::EXACT);
    g.give(g.me, DOUBLER.name, Zone::Battlefield);
    let myr = g.give(g.me, MYR.name, Zone::Hand);
    answer(&mut g, cast(myr));
    let d = answer(&mut g, activate(light));
    answer(&mut g, options(&d)[0]);
    assert_ne!(g.s.object(myr).zone(), Zone::Hand);
    assert_eq!(g.s.player(g.me).mana().amounts(), [0; 6]);
}

/// Each token of a stack of them adds a mana, so two tokens pay {2} and one does not.
#[test]
fn a_stack_of_tokens_pays_with_each_of_them() {
    for count in [1, 2, 3] {
        let mut g = Game::with(&LIGHT_CARDS, LIGHT_DECK, Profile::EXACT);
        let me = g.me;
        let myr = g.give(me, MYR.name, Zone::Hand);
        let mut large = g.s.widen();
        token_stack(&g.t, &mut large, me, &LIGHT, count);
        let mut x = Scratch::<Large>::new();
        let mut activated = 0;
        let mut offered = false;
        loop {
            let Step::Decide(d) = next(&mut large, &g.t, &mut x, &mut Replay) else {
                panic!("the game goes on");
            };
            let choice = if d.kind == DecisionKind::Priority {
                let cast = (0..d.len() as u16).map(Choice).find(|&c| {
                    matches!(d.candidates.option(c), Some(Opt::Cast { slot, .. })
                        if slot == myr.to().unwrap())
                });
                let Some(cast) = cast else { break };
                offered = true;
                cast
            } else {
                activated += u32::from(
                    d.kind == DecisionKind::PaymentPlan
                        && matches!(d.candidates.option(Choice(0)), Some(Opt::Activate { .. })),
                );
                Choice(0)
            };
            apply(&mut large, &g.t, &mut x, &mut Replay, choice);
        }
        assert_eq!(
            (offered, activated),
            if count > 1 { (true, 2) } else { (false, 0) },
            "{count}"
        );
    }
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
