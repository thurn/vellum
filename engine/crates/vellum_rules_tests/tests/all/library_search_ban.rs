//! "Players can't search libraries. Any player may pay {2} for that player to ignore this effect
//! until end of turn." ([`Governed::SearchLibraries`], [`Ability::pay_to_ignore`]), with test-only
//! cards: which searches the ban stops, who may pay and when, and how long the payment lasts.

use vellum_card::effect::build::{
    exile, gain_life, if_then, if_you_do, may, modify, search, search_zones, sequence, target, you,
};
use vellum_card::{
    AbilitySources, Amount, ChosenKind, Cost, Duration, Effect, Governed, Modification, Named,
    Players, Replacement, RuleChange, SpecIx, TargetSpec, When, card, mana,
};
use vellum_kernel::chosen::ChosenValue;
use vellum_kernel::format::Format;
use vellum_kernel::memos::Memo;

use super::LAND;
use super::cast::{Game, cast, index_of};
use crate::facade::card::{Ability, CardDef, Face, Found, ObjectAbility, Purpose, Types};
use crate::facade::filter::Filter;
use crate::facade::ids::{Seat, Slot};
use crate::facade::replacement::event::Event;
use crate::facade::state::{TurnStep, Zone, ZoneKey};
use crate::facade::{
    CardTable, Choice, Decision, DecisionKind, Decklist, GameTable, Large, Opt, Profile, Replay,
    Scratch, State, Step, apply, next,
};

/// The search ban and the way out of it, on a 2/2.
static ARBITER: CardDef = card(
    "Test Arbiter",
    &[Face::EMPTY
        .cost(mana("{1}{W}"))
        .types(Types::CREATURE)
        .power_toughness(2, 2)
        .abilities(&[
            Ability::rule_change(&RuleChange {
                players: Players::EachPlayer,
                what: Governed::SearchLibraries,
                when: When::Never,
            }),
            Ability::pay_to_ignore(mana("{2}")),
        ])],
);

/// "Search your library for a card, put it into your hand, then shuffle."
const TUTOR: u8 = 0;
/// "You may search your library for a card, put it into your hand, then shuffle. If you do, you
/// gain 1 life."
const MAY_TUTOR: u8 = 1;
/// "Search target opponent's library for a card and exile it. Then that player shuffles."
const THEIRS: u8 = 2;
/// "Target creature loses all abilities until end of turn."
const SILENCE: u8 = 3;
/// "Search your graveyard, hand, and library for a creature card and exile it, then shuffle."
const EVERYWHERE: u8 = 4;
/// "Search your library and/or graveyard for a creature card and exile it. If you search your
/// library this way, shuffle."
const EITHER: u8 = 5;
/// "Exile target creature. You may search your library for a card, put it into your hand, then
/// shuffle."
const EXILE_THEN_MAY: u8 = 6;

static DEVICE: CardDef = card(
    "Test Search Device",
    &[Face::EMPTY.types(Types::ARTIFACT).abilities(&[
        Ability::activated(Cost::NONE).effect(&search(you(), Filter::Any, Found::ToHand)),
        Ability::activated(Cost::NONE).effect(&sequence(&[
            may(you(), &search(you(), Filter::Any, Found::ToHand)),
            if_then(if_you_do(), &gain_life(you(), 1)),
        ])),
        Ability::activated(Cost::NONE)
            .targeting(&[TargetSpec::opponent()])
            .effect(&Effect::SearchZones {
                searcher: Players::You,
                owner: &Players::Target(SpecIx::new(0)),
                zones: &[Zone::Library],
                filter: Filter::Any,
                count: Amount::Fixed(1),
                found: Found::Exile,
                either: false,
            }),
        Ability::activated(Cost::NONE)
            .targeting(&[TargetSpec::creature()])
            .effect(&modify(
                target(),
                &[Modification::LoseAllAbilities],
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::NONE).effect(&search_zones(
            Players::You,
            &Players::You,
            &[Zone::Graveyard, Zone::Hand, Zone::Library],
            Filter::Types(Types::CREATURE),
            Found::Exile,
        )),
        Ability::activated(Cost::NONE).effect(&Effect::SearchZones {
            searcher: Players::You,
            owner: &Players::You,
            zones: &[Zone::Library, Zone::Graveyard],
            filter: Filter::Types(Types::CREATURE),
            count: Amount::Fixed(1),
            found: Found::Exile,
            either: true,
        }),
        Ability::activated(Cost::NONE)
            .targeting(&[TargetSpec::creature()])
            .effect(&sequence(&[
                exile(target()),
                may(you(), &search(you(), Filter::Any, Found::ToHand)),
            ])),
    ])],
);

/// "As this enters, choose a card name. Activated abilities of sources with the chosen name can't
/// be activated unless they're mana abilities."
static NEEDLE: CardDef = card(
    "Test Needle",
    &[Face::EMPTY.types(Types::ENCHANTMENT).abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::CardName)),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::ActivateAbilities {
                sources: AbilitySources::Named(Named::Chosen),
                mana_abilities: false,
            },
            when: When::Never,
        }),
    ])],
);

/// "Split second. You gain 1 life." for {1}.
static SPLIT: CardDef = card(
    "Test Split Second",
    &[Face::EMPTY
        .cost(mana("{1}"))
        .types(Types::INSTANT)
        .abilities(&[
            Ability::split_second(),
            Ability::spell().effect(&gain_life(you(), 1)),
        ])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &ARBITER, &DEVICE, &NEEDLE, &SPLIT]);
const DECK: &Decklist = &[
    (30, LAND.name),
    (3, ARBITER.name),
    (1, DEVICE.name),
    (2, NEEDLE.name),
    (1, SPLIT.name),
];

/// The special action of the permanent in `slot`.
fn pays_for(slot: Slot) -> Opt {
    activates(slot, 1)
}

fn activates(slot: Slot, index: u8) -> Opt {
    Opt::Activate {
        slot,
        ability: ObjectAbility::own(index),
    }
}

/// A game in the first player's main phase. They control `arbiters` of the [`ARBITER`], and each
/// player has a [`DEVICE`] and `lands` lands.
struct Banned {
    g: Game,
    arbiters: Vec<Slot>,
    mine: Slot,
    theirs: Slot,
}

fn banned(arbiters: usize, lands: usize) -> Banned {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let (me, them) = (g.me, g.them);
    let arbiters = (0..arbiters)
        .map(|_| g.give(me, ARBITER.name, Zone::Battlefield))
        .collect();
    let mine = g.give(me, DEVICE.name, Zone::Battlefield);
    let theirs = g.give(them, DEVICE.name, Zone::Battlefield);
    for player in [me, them] {
        for _ in 0..lands {
            g.give(player, LAND.name, Zone::Battlefield);
        }
    }
    g.x = Scratch::recording();
    Banned {
        g,
        arbiters,
        mine,
        theirs,
    }
}

impl Banned {
    /// The player with priority activates ability `index` of `device`, and it resolves up to its
    /// first question.
    fn activate(&mut self, device: Slot, index: u8) {
        self.g.pick(activates(device, index));
        self.g.pass_both();
    }

    fn offers(&mut self, option: Opt) -> bool {
        index_of(&self.g.current(), option).is_some()
    }

    fn hand(&self, player: Seat) -> u32 {
        (self.g.s.zone(ZoneKey::Of(player, Zone::Hand))).count()
    }

    /// The players whose libraries were shuffled since the last time this was asked.
    fn shuffled(&mut self) -> Vec<Seat> {
        (self.g.x.events.drain())
            .filter_map(|event| match event {
                Event::LibraryShuffled { player } => Some(player),
                _ => None,
            })
            .collect()
    }

    /// Whether the open decision is a search, answered with any card it may find.
    fn finds(&mut self) -> bool {
        let d = self.g.current();
        if d.kind == DecisionKind::Priority {
            return false;
        }
        assert_eq!(d.prompt.purpose, Purpose::Search);
        self.g.choose(Choice(0));
        true
    }

    /// Plays on, passing, until the next turn begins.
    fn reach_next_turn(&mut self) {
        let turn = self.g.s.turn().number();
        for _ in 0..80 {
            if self.g.s.turn().number() != turn {
                return;
            }
            self.g.decide();
            if self.g.s.turn().number() != turn {
                return;
            }
            self.g.choose(Choice(0));
        }
        panic!("the test did not reach the next turn");
    }
}

/// The ban is on each player, and the instruction after the search still happens.
#[test]
fn a_tutor_of_each_player_finds_nothing_and_still_shuffles() {
    let mut b = banned(1, 0);
    for (player, device) in [(b.g.me, b.mine), (b.g.them, b.theirs)] {
        b.g.main(player);
        b.activate(device, TUTOR);
        assert!(!b.finds());
        assert_eq!(b.hand(player), 0);
        assert_eq!(b.shuffled(), [player]);
    }
}

/// A player can't choose to do what is impossible (see CR 608.2d), so nothing is shuffled and they
/// didn't.
#[test]
fn a_player_may_not_choose_to_search() {
    let mut b = banned(1, 2);
    let (device, arbiter) = (b.mine, b.arbiters[0]);
    let life = b.g.s.player(b.g.me).life();
    b.activate(device, MAY_TUTOR);
    assert_eq!(b.g.current().kind, DecisionKind::Priority);
    assert!(b.shuffled().is_empty());
    assert_eq!(b.g.s.player(b.g.me).life(), life);

    b.g.pick(pays_for(arbiter));
    b.activate(device, MAY_TUTOR);
    assert_eq!(b.g.current().prompt.purpose, Purpose::MaySearch);
}

/// CR 116.3: "If a player takes a special action, that player receives priority afterward." It
/// never uses the stack.
#[test]
fn the_payment_is_not_on_the_stack_and_its_player_keeps_priority() {
    let mut b = banned(1, 2);
    let arbiter = b.arbiters[0];
    b.g.pick(pays_for(arbiter));
    assert!(b.g.s.stack().is_empty());
    let d = b.g.current();
    assert_eq!((d.player, d.kind), (b.g.me, DecisionKind::Priority));
    let tapped = (b.g.s.battlefield().iter())
        .filter(|&&slot| b.g.s.object(slot).is_tapped())
        .count();
    assert_eq!(tapped, 2);
}

/// A player who paid searches as often as told to, on any player's turn, and nobody else may.
#[test]
fn only_the_player_who_paid_searches_and_as_often_as_told_to() {
    let mut b = banned(1, 2);
    let (me, them, mine, theirs) = (b.g.me, b.g.them, b.mine, b.theirs);
    let arbiter = b.arbiters[0];
    // The opponent pays on the first player's turn, for the first player's permanent.
    b.g.s.board().set_priority(them);
    b.g.pick(pays_for(arbiter));
    assert_eq!(b.g.current().player, them);
    for found in 1..=2 {
        b.g.s.board().set_priority(them);
        b.activate(theirs, TUTOR);
        assert!(b.finds());
        assert_eq!(b.hand(them), found);
    }
    b.g.s.board().set_priority(me);
    b.activate(mine, TUTOR);
    assert!(!b.finds());
    assert_eq!(b.hand(me), 0);
}

/// Paying twice would do nothing, so it isn't offered, to the player who paid alone.
#[test]
fn it_is_offered_to_each_player_who_can_pay_and_has_not() {
    let mut b = banned(1, 4);
    let (me, them, arbiter) = (b.g.me, b.g.them, b.arbiters[0]);
    b.g.pick(pays_for(arbiter));
    assert!(!b.offers(pays_for(arbiter)));
    b.g.s.board().set_priority(them);
    assert!(b.offers(pays_for(arbiter)));
    b.g.s.board().set_priority(me);

    let mut poor = banned(1, 1);
    let arbiter = poor.arbiters[0];
    assert!(!poor.offers(pays_for(arbiter)));
}

#[test]
fn it_ends_as_the_turn_does() {
    let mut b = banned(1, 2);
    let (them, theirs, arbiter) = (b.g.them, b.theirs, b.arbiters[0]);
    b.g.s.board().set_priority(them);
    b.g.pick(pays_for(arbiter));
    b.reach_next_turn();
    b.g.main(them);
    let before = b.hand(them);
    b.activate(theirs, TUTOR);
    assert!(!b.finds());
    assert_eq!(b.hand(them), before);
    assert!(b.offers(pays_for(arbiter)));
}

#[test]
fn two_of_them_each_need_a_payment() {
    let mut b = banned(2, 4);
    let mine = b.mine;
    let [first, second] = b.arbiters[..] else {
        panic!("two of them");
    };
    b.g.pick(pays_for(first));
    b.activate(mine, TUTOR);
    assert!(!b.finds());
    assert!(!b.offers(pays_for(first)));
    b.g.pick(pays_for(second));
    b.activate(mine, TUTOR);
    assert!(b.finds());
}

/// See CR 400.7: one that left and came back is a new object, whose effect nobody ignores.
#[test]
fn one_that_comes_back_must_be_paid_for_again() {
    let mut b = banned(1, 4);
    let (mine, arbiter) = (b.mine, b.arbiters[0]);
    b.g.pick(pays_for(arbiter));
    for zone in [Zone::Exile, Zone::Battlefield] {
        let sink = &mut crate::facade::replacement::event::Sink::off();
        let place = crate::facade::zone::Place::Top;
        b.g.s.move_object(sink, arbiter, zone, place).unwrap();
    }
    b.activate(mine, TUTOR);
    assert!(!b.finds());
    b.g.pick(pays_for(arbiter));
    b.activate(mine, TUTOR);
    assert!(b.finds());
}

/// The ban is on who searches, whoever owns the library.
#[test]
fn a_search_of_an_opponents_library_is_stopped_too() {
    let mut b = banned(1, 2);
    let (mine, them, arbiter) = (b.mine, b.g.them, b.arbiters[0]);
    let exiled = |b: &Banned| b.g.s.zone(ZoneKey::Of(them, Zone::Exile)).count();
    b.activate(mine, THEIRS);
    assert!(!b.finds());
    assert_eq!((exiled(&b), b.shuffled()), (0, vec![them]));
    b.g.pick(pays_for(arbiter));
    b.activate(mine, THEIRS);
    assert!(b.finds());
    assert_eq!(exiled(&b), 1);
}

/// "Search your graveyard, hand, and library": the other zones are searched all the same.
#[test]
fn a_search_of_several_zones_still_searches_the_others() {
    let mut b = banned(1, 0);
    let (me, mine) = (b.g.me, b.mine);
    let buried = b.g.give(me, ARBITER.name, Zone::Graveyard);
    b.activate(mine, EVERYWHERE);
    let d = b.g.current();
    let found = (0..d.len())
        .filter(|&i| matches!(d.candidates.option(Choice::at(i)), Some(Opt::Object(_))))
        .count();
    assert_eq!(found, 1, "the one in the library is not among them: {d:?}");
    b.g.pick(Opt::Object(buried));
    assert_eq!(b.g.s.object(buried).zone(), Zone::Exile);
}

/// A player who can't search the library can't choose it (see CR 608.2d), so there is no question of
/// where to search, and the library isn't shuffled.
#[test]
fn a_search_of_either_zone_leaves_the_graveyard_alone_to_choose() {
    let mut b = banned(1, 0);
    let (me, mine) = (b.g.me, b.mine);
    let buried = b.g.give(me, ARBITER.name, Zone::Graveyard);
    b.activate(mine, EITHER);
    // The one card in the graveyard must be found, so nothing at all is asked.
    assert_eq!(b.g.current().kind, DecisionKind::Priority);
    assert_eq!(b.g.s.object(buried).zone(), Zone::Exile);
    assert!(b.shuffled().is_empty());
}

/// The ban is read as the search comes, after the instruction before it: a creature that has just
/// left bans nothing, and one that stays still does when another creature leaves.
#[test]
fn the_ban_is_read_after_the_instruction_before_the_search() {
    for (arbiters, asked) in [(1, true), (2, false)] {
        let mut b = banned(arbiters, 0);
        let (mine, arbiter) = (b.mine, b.arbiters[0]);
        b.g.pick(activates(mine, EXILE_THEN_MAY));
        if b.g.current().kind != DecisionKind::Priority {
            b.g.pick_object(arbiter);
        }
        b.g.pass_both();
        let purpose = b.g.current().prompt.purpose;
        assert_eq!(purpose == Purpose::MaySearch, asked, "{purpose:?}");
        // What the effect does shows once its last question is answered.
        if asked {
            b.g.pick(Opt::No);
        }
        assert_eq!(b.g.s.object(arbiter).zone(), Zone::Exile);
    }
}

#[test]
fn one_with_no_abilities_bans_nothing_and_offers_nothing() {
    let mut b = banned(1, 2);
    let (mine, arbiter) = (b.mine, b.arbiters[0]);
    assert!(b.offers(pays_for(arbiter)));
    b.g.pick(activates(mine, SILENCE));
    b.g.pass_both();
    assert!(!b.offers(pays_for(arbiter)));
    b.activate(mine, TUTOR);
    assert!(b.finds());
}

/// See CR 116.2: a special action is no activated ability, so a ban on the abilities of the
/// permanent doesn't stop it.
#[test]
fn a_ban_on_its_activated_abilities_does_not_stop_the_payment() {
    let mut b = banned(1, 2);
    let (mine, arbiter) = (b.mine, b.arbiters[0]);
    for named in [&ARBITER, &DEVICE] {
        let needle = b.g.give(b.g.them, NEEDLE.name, Zone::Battlefield);
        let name = ChosenValue::Name(Some(b.g.t.index_of(named).unwrap()));
        (b.g.s.board())
            .remember(needle, Memo::Chosen(name))
            .unwrap();
    }
    // The device shows that such a ban is in force.
    assert!(!b.offers(activates(mine, TUTOR)));
    b.g.pick(pays_for(arbiter));
    assert!(b.g.s.stack().is_empty());
}

/// See CR 702.61b: "Players may activate mana abilities and take special actions while a spell with
/// split second is on the stack."
#[test]
fn split_second_does_not_stop_the_payment() {
    let mut b = banned(1, 3);
    let (them, mine, arbiter) = (b.g.them, b.mine, b.arbiters[0]);
    let split = b.g.give(b.g.me, SPLIT.name, Zone::Hand);
    b.g.pick(cast(split));
    assert_eq!(b.g.s.stack().len(), 1);
    assert!(!b.offers(activates(mine, TUTOR)));
    b.g.pick(pays_for(arbiter));
    assert_eq!(b.g.s.stack().len(), 1);
    b.g.choose(Choice(0));
    assert_eq!(b.g.current().player, them);
    b.g.pick(pays_for(arbiter));
    assert_eq!(b.g.s.stack().len(), 1);
}

type LargeSlot = <Large as crate::facade::Layout>::Slot;

/// A game of three seats at P0's main phase.
struct Three {
    t: GameTable,
    s: State<Large>,
    x: Scratch<Large>,
}

impl Three {
    fn put(&mut self, owner: Seat, name: &str) -> LargeSlot {
        let cards = self.s.zone(ZoneKey::Of(owner, Zone::Library))
            | self.s.zone(ZoneKey::Of(owner, Zone::Hand));
        let slot = (crate::fixture_slots(cards))
            .find(|&slot| self.s.definition_name(&self.t, slot) == name)
            .expect("a card of that name");
        self.s.board().place(slot, Zone::Battlefield).unwrap();
        crate::facade::rederive(&mut self.s, &self.t).unwrap();
        slot
    }

    fn decide(&mut self) -> Decision<Large> {
        match next(&mut self.s, &self.t, &mut self.x, &mut Replay) {
            Step::Decide(d) => d,
            Step::Over(o) => panic!("the game ended: {o:?}"),
        }
    }

    fn pick(&mut self, slot: LargeSlot, index: u8) {
        let d = self.decide();
        let option = Opt::Activate {
            slot,
            ability: ObjectAbility::own(index),
        };
        let i = (0..d.len())
            .find(|&i| d.candidates.option(Choice::at(i)) == Some(option))
            .unwrap_or_else(|| panic!("{option:?} not offered in {d:?}"));
        apply(
            &mut self.s,
            &self.t,
            &mut self.x,
            &mut Replay,
            Choice::at(i),
        );
    }

    /// Whether `player`, given priority, finds a card with their `device`.
    fn searches(&mut self, player: Seat, device: LargeSlot) -> bool {
        self.s.board().set_priority(player);
        self.pick(device, TUTOR);
        loop {
            let d = self.decide();
            if d.kind != DecisionKind::Priority {
                assert_eq!((d.player, d.prompt.purpose), (player, Purpose::Search));
                apply(&mut self.s, &self.t, &mut self.x, &mut Replay, Choice(0));
                return true;
            }
            if self.s.stack().is_empty() {
                return false;
            }
            apply(&mut self.s, &self.t, &mut self.x, &mut Replay, Choice(0));
        }
    }
}

#[test]
fn of_three_players_the_one_who_paid_searches_alone() {
    let decks = [DECK; 3];
    let sideboards: [&Decklist; 3] = [&[]; 3];
    let t = GameTable::for_seats(Format::CONSTRUCTED, &CARDS, &decks, &sideboards).unwrap();
    let mut s = State::<Large>::deal(&t, 3, Profile::EXACT).unwrap();
    s.board().begin_at(1, Seat::P0, TurnStep::PrecombatMain);
    let x = Scratch::recording();
    let mut g = Three { t, s, x };
    let seats: Vec<Seat> = g.s.players().in_seat_order().collect();
    let arbiter = g.put(seats[0], ARBITER.name);
    let devices: Vec<LargeSlot> = seats.iter().map(|&p| g.put(p, DEVICE.name)).collect();
    for &player in &seats {
        for _ in 0..2 {
            g.put(player, LAND.name);
        }
    }
    g.s.board().set_priority(seats[1]);
    g.pick(arbiter, 1);
    for (i, &player) in seats.iter().enumerate() {
        assert_eq!(g.searches(player, devices[i]), i == 1, "{player:?}");
    }
}
