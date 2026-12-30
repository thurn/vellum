//! A token whose power and toughness count the counters on the permanent that created it, with
//! test-only cards: which permanent the token names, what it is once that permanent has left, and
//! what each way of copying the token copies.
//!
//! Implements: none. Exercises CR 201.5a (the creator a token's ability names), CR 604.3 and
//! CR 400.7.

use vellum_card::prelude::*;
use vellum_card::{SizedTokens, Subject};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::{CardTable, Decklist, Opt, Profile, Slot};

const SLIME: Amount = Amount::Counters(Objects::Creator, CounterKind::Slime);

/// "This token's power and toughness are each equal to the number of slime counters on [the
/// permanent that created it]."
static OOZE: CardDef = card(
    "Test Ooze",
    &[Face {
        types: Types::CREATURE,
        power: Some(0),
        toughness: Some(0),
        abilities: &[Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(&SLIME, &SLIME)],
        })],
        ..Face::EMPTY
    }],
);

/// "Whenever a creature enters under your control other than a token, put a slime counter on this
/// enchantment, then create an Ooze."
static GRIME: CardDef = card(
    "Test Grime",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::triggered(&Trigger::of(
            TriggerEvent::Enters,
            Subject::A(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Token),
                Filter::Whose(&Players::You),
            ])),
        ))
        .effect(&sequence(&[
            add_counters(this(), CounterKind::Slime, 1),
            create_tokens(you(), &OOZE, 1),
        ]))],
        ..Face::EMPTY
    }],
)
.creating(&[&OOZE]);

const fn creature(abilities: &'static [Ability]) -> Face {
    Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        abilities,
        ..Face::EMPTY
    }
}

const fn instant(abilities: &'static [Ability]) -> Face {
    Face {
        types: Types::INSTANT,
        has_mana_cost: true,
        abilities,
        ..Face::EMPTY
    }
}

static BEAR: CardDef = card("Test Bear", &[creature(&[])]);

/// "You may have this creature enter as a copy of any creature on the battlefield."
static CLONE: CardDef = card(
    "Test Clone",
    &[creature(&[Ability::replacing(
        &Replacement::enter_as_copy(&Filter::Types(Types::CREATURE), None),
    )])],
);

/// "Create a token that's a copy of target creature."
static COPY: CardDef = card(
    "Test Counterpart",
    &[instant(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&create_copy(you(), target()))])],
);

/// "Exile target creature. Create a token that's a copy of it."
static EXILE_AND_COPY: CardDef = card(
    "Test Replica",
    &[instant(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            exile(target()),
            create_copy(you(), target()),
        ]))])],
);

/// "Populate."
static POPULATE: CardDef = card(
    "Test Populate",
    &[instant(&[Ability::spell().effect(&populate())])],
);

/// "Target creature becomes a copy of target creature."
static BECOME: CardDef = card(
    "Test Become",
    &[instant(&[Ability::spell()
        .targeting(&[TargetSpec::creature(), TargetSpec::creature()])
        .effect(
            &const { become_copy(nth_target(0), nth_target(1), Duration::Indefinite) },
        )])],
);

/// "Put a +1/+1 counter on target creature."
static GROW: CardDef = card(
    "Test Grow",
    &[instant(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&add_counters(
            target(),
            CounterKind::PlusOne,
            1,
        ))])],
);

/// "Return all enchantments to their owners' hands."
static WASH: CardDef = card(
    "Test Wash",
    &[instant(&[Ability::spell().effect(&return_to_hand(
        Objects::All {
            zone: Zone::Battlefield,
            filter: Filter::Types(Types::ENCHANTMENT),
        },
    ))])],
);

/// The X/X token of [`SIZED`].
static SPIRIT: CardDef = card(
    "Test Spirit",
    &[Face {
        types: Types::CREATURE,
        power: Some(0),
        toughness: Some(0),
        abilities: &[Ability::sized_by_x()],
        ..Face::EMPTY
    }],
);

/// "Create an X/X Spirit, where X is 3."
static SIZED: CardDef = card(
    "Test Sized",
    &[instant(&[Ability::spell().effect(
        &Effect::CreateSizedTokens(&SizedTokens {
            player: Players::You,
            token: &SPIRIT,
            count: Amount::Fixed(1),
            size: Amount::Fixed(3),
        }),
    )])],
)
.creating(&[&SPIRIT]);

/// "When this enchantment enters, create a token that's a copy of target nontoken creature. When
/// this enchantment leaves the battlefield, exile the token. When the token leaves the battlefield,
/// sacrifice this enchantment."
static DANCE: CardDef = card(
    "Test Dance",
    &[Face {
        types: Types::ENCHANTMENT,
        has_mana_cost: true,
        abilities: &[
            Ability::triggered(&Trigger::ENTERS)
                .target(&TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Not(&Filter::Token)]),
                ))
                .effect(&create_copy(you(), target())),
            Ability::triggered(&Trigger::LEAVES)
                .effect(&exile(permanents(Filter::CreatedWithThis))),
            Ability::triggered(&Trigger::of(
                vellum_card::TriggerEvent::Leaves,
                Subject::A(Filter::CreatedWithThis),
            ))
            .effect(&sacrifice(this())),
        ],
        ..Face::EMPTY
    }],
);

/// "Exile target permanent."
static BANISH: CardDef = card(
    "Test Banish",
    &[instant(&[Ability::spell()
        .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
        .effect(&exile(target()))])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &DANCE,
    &BANISH,
    &GRIME,
    &BEAR,
    &CLONE,
    &COPY,
    &EXILE_AND_COPY,
    &POPULATE,
    &BECOME,
    &GROW,
    &WASH,
    &SIZED,
]);
const DECK: &Decklist = &[
    (26, "Test Land"),
    (2, "Test Dance"),
    (2, "Test Banish"),
    (4, "Test Bear"),
    (2, "Test Grime"),
    (1, "Test Clone"),
    (1, "Test Counterpart"),
    (1, "Test Replica"),
    (1, "Test Populate"),
    (1, "Test Become"),
    (3, "Test Grow"),
    (1, "Test Wash"),
    (1, "Test Sized"),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

/// Resolves everything on the stack.
fn settle(g: &mut Game) {
    while !g.s.stack().is_empty() {
        g.pass_both();
    }
    // The state-based actions are performed as a player would receive priority. One with nothing to
    // do passes at once, so the player gets it back.
    g.decide();
    g.main(g.me);
}

/// The player with priority casts the free card `name` at `targets`, and it and what it causes
/// resolve.
fn casts(g: &mut Game, name: &str, targets: &[Slot]) -> Slot {
    let card = g.give(g.me, name, Zone::Hand);
    g.pick(cast(card));
    for &target in targets {
        g.pick_object(target);
    }
    settle(g);
    card
}

/// The slots of the permanents named `name`, and the power and toughness of each.
fn sizes(g: &mut Game, name: &str) -> Vec<(Slot, i64, i64)> {
    g.current();
    (g.s.battlefield().iter())
        .filter(|&&slot| g.s.names_of(&g.t, slot).include(name))
        .map(|&slot| {
            let derived = g.s.derived(slot);
            (slot, derived.power.into(), derived.toughness.into())
        })
        .collect()
}

/// The size of each Ooze, smallest first.
fn oozes(g: &mut Game) -> Vec<i64> {
    let mut found: Vec<i64> = (sizes(g, OOZE.name).into_iter())
        .map(|(_, power, toughness)| {
            assert_eq!(power, toughness);
            power
        })
        .collect();
    found.sort_unstable();
    found
}

/// A game in which the player has a Test Grime with one counter and its Ooze, which is returned.
fn with_an_ooze() -> (Game, Slot) {
    let mut g = game();
    g.give(g.me, GRIME.name, Zone::Battlefield);
    casts(&mut g, BEAR.name, &[]);
    let found = sizes(&mut g, OOZE.name);
    assert_eq!(found.len(), 1);
    let (ooze, ..) = found[0];
    assert_eq!(oozes(&mut g), [1]);
    (g, ooze)
}

/// Each Ooze follows the counters as more are put on the permanent that created it.
#[test]
fn every_token_grows_with_its_creator() {
    let (mut g, _) = with_an_ooze();
    casts(&mut g, BEAR.name, &[]);
    assert_eq!(oozes(&mut g), [2, 2]);
}

/// With two creators, each token counts the counters on its own.
#[test]
fn a_token_counts_only_the_counters_on_its_own_creator() {
    let (mut g, _) = with_an_ooze();
    g.give(g.me, GRIME.name, Zone::Battlefield);
    let card = g.give(g.me, BEAR.name, Zone::Hand);
    g.pick(cast(card));
    g.pass_both();
    // The two triggers are ordered by their controller, if that is asked at all.
    while g.s.stack().len() < 2 {
        let first = g.current().candidates.option(crate::facade::Choice(0));
        g.pick(first.expect("an order of the triggers"));
    }
    settle(&mut g);
    // The first has two counters and two tokens, and the second one of each.
    assert_eq!(oozes(&mut g), [1, 2, 2]);
}

/// The token of a creator that has left is 0/0. One kept alive by a +1/+1 counter stays 1/1 when
/// the same card is a permanent again, a new object with counters of its own.
#[test]
fn a_creator_that_left_and_came_back_is_another_object() {
    let (mut g, ooze) = with_an_ooze();
    casts(&mut g, GROW.name, &[ooze]);
    assert_eq!(oozes(&mut g), [2]);
    casts(&mut g, BEAR.name, &[]);
    assert_eq!(oozes(&mut g), [2, 3]);
    casts(&mut g, WASH.name, &[]);
    assert_eq!(sizes(&mut g, OOZE.name), [(ooze, 1, 1)]);
    let grime = (g.s.battlefield().iter().copied()).find(|&slot| g.s.created_by(slot).is_some());
    assert_eq!(grime, None);
    let returned = g.give(g.me, GRIME.name, Zone::Battlefield);
    casts(&mut g, BEAR.name, &[]);
    assert_eq!(oozes(&mut g), [1, 1]);
    assert_eq!(g.s.created_by(ooze), None);
    let created = (g.s.battlefield().iter()).filter(|&&s| g.s.created_by(s) == Some(returned));
    assert_eq!(created.count(), 1);
}

/// A trigger resolves after its source has left: the token it creates names a permanent that is
/// not there, so it is 0/0 and dies.
#[test]
fn a_creator_that_left_before_its_ability_resolved_makes_no_lasting_token() {
    let mut g = game();
    g.give(g.me, GRIME.name, Zone::Battlefield);
    let wash = g.give(g.me, WASH.name, Zone::Hand);
    let bear = g.give(g.me, BEAR.name, Zone::Hand);
    g.pick(cast(bear));
    g.pass_both();
    assert_eq!(g.s.stack().len(), 1, "the trigger");
    g.pick(cast(wash));
    settle(&mut g);
    assert!(oozes(&mut g).is_empty());
}

/// Every way of copying the token copies an ability that names the creator of the original.
#[test]
fn every_copy_names_the_creator_of_the_token_it_copies() {
    let copies: [(&str, bool); 4] = [
        (COPY.name, true),
        (POPULATE.name, false),
        (CLONE.name, false),
        (EXILE_AND_COPY.name, true),
    ];
    for (name, targeted) in copies {
        let (mut g, ooze) = with_an_ooze();
        // Another creator with no counters, which no copy names.
        g.give(g.me, GRIME.name, Zone::Battlefield);
        if name == CLONE.name {
            let clone = g.give(g.me, name, Zone::Hand);
            g.pick(cast(clone));
            g.pass_both();
            g.pick(Opt::Object(ooze));
            settle(&mut g);
            assert_eq!(oozes(&mut g), [1, 1], "{name}");
        } else {
            casts(&mut g, name, &[ooze][..usize::from(targeted)]);
            let left = usize::from(name != EXILE_AND_COPY.name) + 1;
            assert_eq!(oozes(&mut g), vec![1; left], "{name}");
        }
    }
}

/// A permanent that becomes a copy of the token names the same creator, and stays 0/0 plus its own
/// counters once that has left.
#[test]
fn a_permanent_that_becomes_a_copy_names_the_creator() {
    let (mut g, ooze) = with_an_ooze();
    let (bear, ..) = sizes(&mut g, BEAR.name)[0];
    casts(&mut g, BECOME.name, &[bear, ooze]);
    assert_eq!(oozes(&mut g), [1, 1]);
    casts(&mut g, BEAR.name, &[]);
    assert_eq!(oozes(&mut g), [2, 2, 2]);
    casts(&mut g, WASH.name, &[]);
    assert!(oozes(&mut g).is_empty());
}

/// Populate copies the size of an X/X token, which its creator defined (see CR 707.2).
#[test]
fn populate_copies_the_size_of_a_sized_token() {
    let mut g = game();
    casts(&mut g, SIZED.name, &[]);
    casts(&mut g, POPULATE.name, &[]);
    let found = sizes(&mut g, SPIRIT.name);
    assert_eq!(found.len(), 2);
    assert!(
        found
            .iter()
            .all(|&(_, power, toughness)| (power, toughness) == (3, 3))
    );
}

/// A game in which the opponent has a Test Bear and the player two Test Dances, each with a token copy
/// of it: the Bear, and each Dance with its token.
fn with_two_dances() -> (Game, Slot, [(Slot, Slot); 2]) {
    let mut g = game();
    let bear = g.give(g.them, BEAR.name, Zone::Battlefield);
    let pairs = [(); 2].map(|()| {
        let before: Vec<Slot> = g.s.battlefield().to_vec();
        let dance = casts(&mut g, DANCE.name, &[]);
        let token = (g.s.battlefield().iter().copied())
            .find(|slot| *slot != dance && !before.contains(slot))
            .expect("a token");
        assert!(g.s.object(token).is_token());
        (dance, token)
    });
    (g, bear, pairs)
}

fn is_here(g: &Game, slot: Slot) -> bool {
    g.s.battlefield().contains(&slot)
}

/// Of two permanents that each made a token, only the one whose token leaves is sacrificed (see
/// CR 607.2a), and neither is as the copied creature leaves.
#[test]
fn a_permanent_triggers_only_on_its_own_token_leaving() {
    let (mut g, bear, [(first, one), (second, two)]) = with_two_dances();
    casts(&mut g, BANISH.name, &[two]);
    assert!(!is_here(&g, second) && !is_here(&g, two));
    assert!(is_here(&g, first) && is_here(&g, one));
    casts(&mut g, BANISH.name, &[bear]);
    assert!(is_here(&g, first) && is_here(&g, one));
}

/// The other way round: a permanent that leaves takes its own token alone.
#[test]
fn a_permanent_that_leaves_exiles_only_its_own_token() {
    let (mut g, _, [(first, one), (second, two)]) = with_two_dances();
    casts(&mut g, BANISH.name, &[first]);
    assert!(!is_here(&g, first) && !is_here(&g, one));
    assert!(is_here(&g, second) && is_here(&g, two));
}
