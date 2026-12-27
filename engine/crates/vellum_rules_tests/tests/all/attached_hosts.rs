//! Abilities of an Aura that read what it enchants, with test-only cards: "nontoken creatures you
//! control enter as a copy of enchanted creature" ([`Replacement::enter_as_copies_of_host`]), "when
//! this Aura enters attached to a creature" ([`vellum_card::TriggerEvent::EntersAttached`]), and "as
//! long as its controller controls no other creatures", which counts what the controller of the
//! enchanted creature controls, and "for each card in its controller's hand".

use vellum_card::prelude::*;

use super::LAND;
use super::cast::{Game, cast};
use super::events::{create_tokens, with_game};
use crate::facade::continuous::layers;
use crate::facade::ids::{Seat, Slot};
use crate::facade::replacement::event::TokenEntry;
use crate::facade::state::Zone;
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Profile};

const FREE: Face = Face {
    has_mana_cost: true,
    ..Face::EMPTY.cost(ManaCost::NONE)
};
const AURA: Face = Face {
    subtypes: vellum_card::SubtypeWords::new(Subtypes::of(&[Subtype::Aura])),
    ..FREE.types(Types::ENCHANTMENT)
};

const HOST: Filter = creature();
const YOURS: Filter = Filter::All(&[nontoken(), creature(), yours()]);

static MIRROR: CardDef = card(
    "Test Mirror Aura",
    &[AURA.abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&const { Trigger::this_enters_attached(&HOST) }).effect(&become_copy(
            permanents(Filter::All(&[
                nontoken(),
                creature(),
                yours(),
                Filter::Not(&Filter::OneOf(&that_card())),
            ])),
            that_card(),
            Duration::Indefinite,
        )),
        Ability::replacing(&const { Replacement::enter_as_copies_of_host(&YOURS) }),
    ])],
);
static LONELY: CardDef = card(
    "Test Lonely Aura",
    &[AURA.abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: Some(Condition::Compare(
                Amount::Count(&Objects::InZoneOf {
                    zone: vellum_card::Zone::Battlefield,
                    players: &Players::ControllerOf(Objects::AttachedTo),
                    filter: creature(),
                }),
                Comparison::AtMost,
                Amount::Fixed(1),
            )),
            modifications: &[Modification::AddKeywords(Keywords::INTIMIDATE)],
        }),
    ])],
);
static LEARNED: CardDef = card(
    "Test Learned Aura",
    &[AURA.abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::plus_pt_by(
                &const { Amount::Count(&HOSTS_HAND) },
                &Amount::Fixed(0),
            )],
        }),
    ])],
);
const HOSTS_HAND: Objects = Objects::InZoneOf {
    zone: vellum_card::Zone::Hand,
    players: &Players::ControllerOf(Objects::AttachedTo),
    filter: Filter::Any,
};
static SMALL: CardDef = card(
    "Test Small",
    &[FREE.types(Types::CREATURE).power_toughness(2, 9)],
);
static BIG: CardDef = card(
    "Test Big",
    &[FREE.types(Types::CREATURE).power_toughness(5, 9)],
);
static HUGE: CardDef = card(
    "Test Huge",
    &[FREE.types(Types::CREATURE).power_toughness(7, 9)],
);
static PLAIN: CardDef = card(
    "Test Plain",
    &[FREE.types(Types::CREATURE).power_toughness(1, 1)],
);
static REMOVAL: CardDef = card(
    "Test Removal",
    &[FREE.types(Types::INSTANT).abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&destroy(target()))])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &MIRROR, &LONELY, &LEARNED, &SMALL, &BIG, &HUGE, &PLAIN, &REMOVAL,
]);
const DECK: &Decklist = &[
    (30, LAND.name),
    (2, MIRROR.name),
    (1, LONELY.name),
    (1, LEARNED.name),
    (2, SMALL.name),
    (1, BIG.name),
    (1, HUGE.name),
    (3, PLAIN.name),
    (1, REMOVAL.name),
];

fn game() -> Game {
    Game::with(&CARDS, DECK, Profile::EXACT)
}

fn power(g: &mut Game, slot: Slot) -> i64 {
    layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    g.s.power(&g.t, slot).into()
}

/// Creates a token that is a copy of [`PLAIN`] under the control of the controller of `by`.
fn token(g: &mut Game, by: Slot) -> Slot {
    layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
    let mut made = None;
    with_game(&g.t, &mut g.s, &mut g.x, by, |game, resolution| {
        let tokens = create_tokens(game, resolution, &PLAIN, 1, TokenEntry::default());
        made = tokens.sole();
    });
    made.expect("a token")
}

/// The starting player casts the card named `name` at `host`, if given, and the spell resolves.
fn enters(g: &mut Game, name: &str, host: Option<Slot>) -> Slot {
    let slot = g.give(g.me, name, Zone::Hand);
    g.pick(cast(slot));
    if let Some(host) = host {
        g.pick_object(host);
    }
    g.pass_both();
    slot
}

#[test]
fn your_nontoken_creatures_become_copies_and_later_ones_enter_as_copies() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    // The enchanted creature may be another player's.
    let host = g.give(them, BIG.name, Zone::Battlefield);
    let theirs = g.give(them, SMALL.name, Zone::Battlefield);
    let mine = g.give(me, SMALL.name, Zone::Battlefield);
    let old_token = token(&mut g, mine);
    let aura = enters(&mut g, MIRROR.name, Some(host));
    assert_eq!(power(&mut g, mine), 2, "the trigger waits");
    g.pass_both();
    assert_eq!(power(&mut g, mine), 5);
    assert_eq!(power(&mut g, theirs), 2, "not yours");
    assert_eq!(power(&mut g, old_token), 1, "a token");
    let later = enters(&mut g, PLAIN.name, None);
    assert_eq!(power(&mut g, later), 5);
    let created = token(&mut g, mine);
    assert_eq!(power(&mut g, created), 1, "a token enters as itself");
    let given = g.give(me, PLAIN.name, Zone::Hand);
    g.s.board().place(aura, Zone::Graveyard).unwrap();
    assert_eq!(power(&mut g, later), 5, "it stays a copy");
    g.pick(cast(given));
    g.pass_both();
    assert_eq!(power(&mut g, given), 1, "the Aura has left");
}

/// The copies are of the creature it entered attached to, though the Aura has moved since.
#[test]
fn the_trigger_copies_the_first_host() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let first = g.give(them, BIG.name, Zone::Battlefield);
    let second = g.give(them, HUGE.name, Zone::Battlefield);
    let mine = g.give(me, SMALL.name, Zone::Battlefield);
    let aura = enters(&mut g, MIRROR.name, Some(first));
    g.s.board().attach(aura, second);
    g.pass_both();
    assert_eq!(power(&mut g, mine), 5);
    let later = enters(&mut g, PLAIN.name, None);
    assert_eq!(
        power(&mut g, later),
        7,
        "the static ability reads the new host"
    );
}

/// See CR 608.2h: "the effect uses the object's last known information."
#[test]
fn the_trigger_copies_a_host_that_has_left() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let host = g.give(them, BIG.name, Zone::Battlefield);
    let mine = g.give(me, SMALL.name, Zone::Battlefield);
    let aura = enters(&mut g, MIRROR.name, Some(host));
    let removal = g.give(me, REMOVAL.name, Zone::Hand);
    g.pick(cast(removal));
    g.pick_object(host);
    g.pass_both();
    // The state-based actions put the Aura into the graveyard before its ability resolves.
    g.decide();
    assert_eq!(g.s.object(host).zone(), Zone::Graveyard);
    while !g.s.stack().is_empty() {
        g.pass_both();
    }
    assert_eq!(g.s.object(aura).zone(), Zone::Graveyard);
    assert_eq!(power(&mut g, mine), 5);
}

/// See CR 616.1c: the controller of the entering creature chooses the one applied last.
#[test]
fn two_auras_on_different_creatures_are_ordered() {
    let mut g = game();
    let them = g.them;
    let big = g.give(them, BIG.name, Zone::Battlefield);
    let huge = g.give(them, HUGE.name, Zone::Battlefield);
    for host in [big, huge] {
        enters(&mut g, MIRROR.name, Some(host));
        g.pass_both();
    }
    let slot = g.give(g.me, PLAIN.name, Zone::Hand);
    g.pick(cast(slot));
    g.pass_both();
    assert_eq!(g.current().kind, DecisionKind::ChooseObject);
    g.pick(Opt::Object(big));
    assert_eq!(power(&mut g, slot), 5);
}

#[test]
fn a_lonely_creature_is_counted_for_its_own_controller() {
    let mut g = game();
    let (me, them): (Seat, Seat) = (g.me, g.them);
    let host = g.give(them, BIG.name, Zone::Battlefield);
    let mine = g.give(me, SMALL.name, Zone::Battlefield);
    enters(&mut g, LONELY.name, Some(host));
    let intimidates = |g: &mut Game| {
        layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
        g.s.keywords(&g.t, host).contains(Keywords::INTIMIDATE)
    };
    assert!(intimidates(&mut g), "the Aura's controller has a creature");
    let other = token(&mut g, host);
    assert!(!intimidates(&mut g));
    g.s.board().place(other, Zone::Graveyard).unwrap();
    assert!(intimidates(&mut g));
    assert!(!g.s.keywords(&g.t, mine).contains(Keywords::INTIMIDATE));
}

/// The hand is that of whoever controls the enchanted creature now, never the Aura's controller's
/// (see CR 109.5), and the bonus follows each card that enters or leaves it.
#[test]
fn a_learned_creature_counts_the_hand_of_its_own_controller() {
    let mut g = game();
    let (me, them) = (g.me, g.them);
    let host = g.give(them, SMALL.name, Zone::Battlefield);
    let mine = g.give(me, SMALL.name, Zone::Battlefield);
    let aura = enters(&mut g, LEARNED.name, Some(host));
    let hand = |g: &Game, seat| i64::from(g.s.hand_size(seat));
    let theirs = hand(&g, them);
    assert_eq!(power(&mut g, host), 2 + theirs);
    g.give(me, PLAIN.name, Zone::Hand);
    assert_eq!(power(&mut g, host), 2 + theirs, "the Aura's controller's");
    g.give(them, PLAIN.name, Zone::Hand);
    assert_eq!(power(&mut g, host), 3 + theirs);
    g.s.board().attach(aura, mine);
    g.give(me, BIG.name, Zone::Hand);
    let yours = hand(&g, me);
    assert_ne!(yours, hand(&g, them));
    assert_eq!(power(&mut g, host), 2);
    assert_eq!(power(&mut g, mine), 2 + yours);
}
