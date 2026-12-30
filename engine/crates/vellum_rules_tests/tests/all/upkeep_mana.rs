//! Mana that is spent only to pay cumulative upkeep costs ([`AlsoPays::CumulativeUpkeep`]): of a mana
//! ability that adds one of two amounts, and added to the tap of a land for such a payment alone
//! ([`ManaChange::MayAddRestricted`]). And a cumulative upkeep of mana and life together (see
//! [CR 702.24a]).
//!
//! [CR 702.24a]: https://yawgatog.com/resources/magic-rules/#R70224a

use vellum_card::prelude::{
    Ability, CardDef, Cost, CostPart, CounterKind, Face, Filter, ManaColor, ManaRestriction,
    ManaSet, Purpose, Subtype, Subtypes, Supertypes, Term, TurnStep, Types, card, mana,
};
use vellum_card::{AbilityIx, ManaChange, ObjectAbility};

use super::cast::Game;
use crate::facade::ids::{Seat, Slot};
use crate::facade::profile::Payment;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, Decision, DecisionKind, Decklist, Opt, PlayerSet, Profile};

const ENCHANTMENT: Face = Face::EMPTY
    .cost(vellum_card::ManaCost::NONE)
    .types(Types::ENCHANTMENT);

const fn upkeep(cost: &'static str) -> Ability {
    Ability::cumulative_upkeep(Cost::mana(mana(cost)))
}

/// "Cumulative upkeep {1}{U}"
static OWED: CardDef = card("Test Owed", &[ENCHANTMENT.abilities(&[upkeep("{1}{U}")])]);
/// "Cumulative upkeep—Pay {B} and 1 life."
static DARKNESS: CardDef = card(
    "Test Darkness",
    &[ENCHANTMENT.abilities(&[Ability::cumulative_upkeep(Cost::of(
        mana("{B}"),
        &[CostPart::Life(1)],
    ))])],
);
/// "Whenever an Island is tapped for mana, its controller may add an additional {U}. If that Island is
/// snow, its controller may add an additional {U}{U} instead. Spend this mana only to pay cumulative
/// upkeep costs."
static FALL: CardDef = card(
    "Test Fall",
    &[
        ENCHANTMENT.abilities(&[Ability::mana_change(&ManaChange::MayAddRestricted {
            tapped: Filter::Subtype(Subtype::Island),
            added: ManaSet::one(ManaColor::Blue),
            instead: Some((
                Filter::Supertypes(Supertypes::SNOW),
                ManaSet::of(ManaColor::Blue, 2),
            )),
            spend: &ManaRestriction::CUMULATIVE_UPKEEP,
        })]),
    ],
);
/// "{T}: Add {U} or {C}{U}. Spend this mana only to pay cumulative upkeep costs."
static HORN: CardDef = card(
    "Test Horn",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::mana_of(
            Cost::TAP,
            &Term::or_with(ManaColor::Blue, ManaColor::Colorless),
        )
        .spent_only(&ManaRestriction::CUMULATIVE_UPKEEP)])],
);
/// "{2}, {T}: Add {U}{U}{U}{U}."
static ENGINE: CardDef = card(
    "Test Engine",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::mana(
            Cost::of(mana("{2}"), &[CostPart::TAP]),
            ManaSet::of(ManaColor::Blue, 4),
        )])],
);
static ISLAND: CardDef = card(
    "Test Isle",
    &[Face::EMPTY
        .types(Types::LAND)
        .subtypes(Subtypes::of(&[Subtype::Island]))],
);
static SNOWY: CardDef = card(
    "Test Snowy Isle",
    &[Face::EMPTY
        .types(Types::LAND)
        .supertypes(Supertypes::SNOW)
        .subtypes(Subtypes::of(&[Subtype::Island]))],
);
static SWAMP: CardDef = card(
    "Test Bog",
    &[Face::EMPTY
        .types(Types::LAND)
        .subtypes(Subtypes::of(&[Subtype::Swamp]))],
);
static SPELL: CardDef = card(
    "Test Spell",
    &[Face::EMPTY.types(Types::INSTANT).cost(mana("{U}"))],
);

static CARDS: CardTable = CardTable::new(&[
    &OWED, &DARKNESS, &FALL, &HORN, &ENGINE, &ISLAND, &SNOWY, &SWAMP, &SPELL,
]);
const DECK: &Decklist = &[
    (1, OWED.name),
    (1, DARKNESS.name),
    (2, FALL.name),
    (1, HORN.name),
    (1, ENGINE.name),
    (8, ISLAND.name),
    (8, SNOWY.name),
    (20, SWAMP.name),
    (2, SPELL.name),
];

/// A game in which `player` controls `card` with `ages` age counters on it.
fn aged(player: impl Fn(&Game) -> Seat, card: &CardDef, ages: u8) -> (Game, Slot) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let slot = g.give(player(&g), card.name, Zone::Battlefield);
    if ages > 0 {
        let mut board = g.s.board();
        board.set_counters(slot, CounterKind::Age, ages).unwrap();
    }
    (g, slot)
}

fn my(g: &Game) -> Seat {
    g.me
}

/// Passes priority until `player`'s next upkeep asks for a payment, or is over.
fn next_payment(g: &mut Game, player: Seat) -> Option<Decision> {
    let turn = g.s.turn().number();
    loop {
        let d = g.decide();
        if d.prompt.purpose == Purpose::UnlessPays {
            return Some(d);
        }
        if g.s.turn().number() > turn
            && g.s.turn().active() == player
            && g.s.turn().step() > TurnStep::Upkeep
        {
            return None;
        }
        g.choose(Choice(0));
    }
}

fn zone(g: &Game, slot: Slot) -> Zone {
    g.s.object(slot).zone()
}

fn unspent(g: &Game, player: Seat) -> usize {
    let player = g.s.player(player);
    let plain: u8 = player.mana().amounts().iter().sum();
    usize::from(plain) + player.remembered_mana().len()
}

/// The mana and the life are one cost, for each counter. A player with exactly the life pays, and one
/// with less is not asked.
#[test]
fn mana_and_life_are_paid_together_or_not_at_all() {
    for (life, swamps, pays) in [(2, 2, true), (1, 2, false), (20, 1, false)] {
        let (mut g, card) = aged(my, &DARKNESS, 1);
        let me = g.me;
        for _ in 0..swamps {
            g.give(me, SWAMP.name, Zone::Battlefield);
        }
        g.s.board().set_life(me, life);
        let asked = next_payment(&mut g, me);
        assert_eq!(asked.is_some(), pays, "{life} life and {swamps} lands");
        let Some(d) = asked else {
            assert_eq!(zone(&g, card), Zone::Graveyard);
            assert_eq!(g.s.player(me).life(), life);
            continue;
        };
        assert_eq!((d.prompt.cost, d.prompt.count), (mana("{B}{B}"), 2));
        g.pick(Opt::Yes);
        assert_eq!(g.s.player(me).life(), 0);
    }
}

/// {C}{U} pays the generic and the colored part, and the ability pays for no spell.
#[test]
fn the_restricted_mana_pays_an_upkeep_and_no_spell() {
    let (mut g, card) = aged(my, &OWED, 0);
    let me = g.me;
    let horn = g.give(me, HORN.name, Zone::Battlefield);
    let spell = g.give(me, SPELL.name, Zone::Hand);
    g.main(me);
    assert!(!g.offers_cast(spell));
    assert!(next_payment(&mut g, me).is_some());
    g.pick(Opt::Yes);
    assert!(g.s.object(horn).is_tapped());
    assert_eq!(zone(&g, card), Zone::Battlefield);
    assert_eq!(unspent(&g, me), 0);
}

/// Tapped for its own sake, it asks which of the two amounts to add.
#[test]
fn a_player_who_taps_it_says_which_amount_to_add() {
    for (answer, made) in [(Opt::Yes, 2), (Opt::No, 1)] {
        let (mut g, _) = aged(my, &OWED, 0);
        let me = g.me;
        let horn = g.give(me, HORN.name, Zone::Battlefield);
        let spell = g.give(me, SPELL.name, Zone::Hand);
        // A player who could only make mana isn't asked at priority.
        g.give(me, SWAMP.name, Zone::Hand);
        g.s.set_profile(Profile {
            taps_mana: PlayerSet::only(me),
            ..Profile::EXACT
        });
        g.main(me);
        g.pick(Opt::Activate {
            slot: horn,
            ability: ObjectAbility::Own(AbilityIx::new(0)),
        });
        let d = g.decide();
        assert_eq!(d.kind, DecisionKind::YesNo, "{d:?}");
        g.pick(answer);
        assert_eq!(g.s.player(me).remembered_mana().len(), made);
        assert_eq!(unspent(&g, me), made);
        assert!(!g.offers_cast(spell));
    }
}

/// One Island makes two mana for an upkeep, a snow one three, for whoever controls it.
#[test]
fn an_island_makes_more_for_the_upkeep_of_its_controller() {
    for (land, ages, pays) in [
        (&ISLAND, 0, true),
        (&ISLAND, 1, false),
        (&SNOWY, 0, true),
        (&SNOWY, 1, false),
        (&SWAMP, 0, false),
    ] {
        for mine in [true, false] {
            let owner = move |g: &Game| if mine { g.me } else { g.them };
            let (mut g, card) = aged(owner, &OWED, ages);
            let (me, player) = (g.me, owner(&g));
            g.give(me, FALL.name, Zone::Battlefield);
            g.give(player, land.name, Zone::Battlefield);
            let asked = next_payment(&mut g, player).is_some();
            assert_eq!(asked, pays, "{} with {ages} counters", land.name);
            if asked {
                g.pick(Opt::Yes);
                assert_eq!(zone(&g, card), Zone::Battlefield);
                // A snow Island makes one mana more than the {1}{U}.
                assert_eq!(unspent(&g, player), usize::from(land.name == SNOWY.name));
            }
        }
    }
}

/// Two of them each add their mana to one tap.
#[test]
fn two_of_them_each_add_their_mana() {
    let (mut g, card) = aged(my, &OWED, 1);
    let me = g.me;
    for _ in 0..2 {
        g.give(me, FALL.name, Zone::Battlefield);
    }
    g.give(me, SNOWY.name, Zone::Battlefield);
    assert!(next_payment(&mut g, me).is_some());
    g.pick(Opt::Yes);
    assert_eq!(zone(&g, card), Zone::Battlefield);
    assert_eq!(unspent(&g, me), 1);
}

/// The mana that is added pays no price of another mana ability, nor for a spell, and is not made at
/// any other time.
#[test]
fn the_added_mana_pays_nothing_else() {
    let (mut g, card) = aged(my, &OWED, 1);
    let me = g.me;
    g.give(me, FALL.name, Zone::Battlefield);
    let island = g.give(me, ISLAND.name, Zone::Battlefield);
    g.give(me, ENGINE.name, Zone::Battlefield);
    // The engine's {2} would need the Island's own {U} and the one that is added.
    assert!(next_payment(&mut g, me).is_none());
    assert_eq!(zone(&g, card), Zone::Graveyard);
    g.s.set_profile(Profile {
        taps_mana: PlayerSet::only(me),
        ..Profile::EXACT
    });
    g.main(me);
    g.pick(Opt::Mana {
        slot: island,
        color: ManaColor::Blue,
    });
    assert_eq!(unspent(&g, me), 1);
}

/// Tapping by hand toward the upkeep adds the mana too.
#[test]
fn a_payment_by_hand_adds_the_mana() {
    let (mut g, card) = aged(my, &OWED, 0);
    let me = g.me;
    g.give(me, FALL.name, Zone::Battlefield);
    let island = g.give(me, ISLAND.name, Zone::Battlefield);
    assert!(next_payment(&mut g, me).is_some());
    g.s.set_profile(Profile {
        payment: Payment::Manual,
        ..Profile::EXACT
    });
    g.pick(Opt::Yes);
    for _ in 0..6 {
        let d = g.current();
        if d.prompt.purpose != Purpose::Mana {
            break;
        }
        g.choose(Choice(0));
    }
    assert!(g.s.object(island).is_tapped());
    assert_eq!(zone(&g, card), Zone::Battlefield);
    assert_eq!(unspent(&g, me), 0);
}
