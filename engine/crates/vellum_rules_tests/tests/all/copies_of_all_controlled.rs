//! "Copy all spells you control, then copy all other activated and triggered abilities you control.
//! You may choose new targets for the copies" ([`StackEffect::CopyControlledExceptSelf`]) at three
//! seats, on test-only cards: what is copied, in what order (see CR 405.3), and an entry that
//! stands for many alike triggers.

use vellum_card::prelude::*;
use vellum_card::{Purpose, Subject};
use vellum_kernel::ids::LargeSlot;
use vellum_kernel::stacks::TriggerBatch as _;

use super::LAND;
use super::target_chosen_by_another::Pod;
use crate::facade::ids::Seat;
use crate::facade::state::{StackItem, Zone as In, ZoneKey};
use crate::facade::{CardTable, Choice, Decision, DecisionKind, Decklist, Large, Opt};

const fn instant(abilities: &'static [Ability]) -> Face {
    Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(abilities)
}

static ECHO: CardDef = card(
    "Test Echo",
    &[instant(&[Ability::spell().effect(&Effect::OnStack(
        StackEffect::CopyControlledExceptSelf,
    ))])],
);

const ONE_DAMAGE: Effect = deal_damage_to_any_target(1);

/// "Test Shock deals 1 damage to any target."
static SHOCK: CardDef = card(
    "Test Shock",
    &[instant(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&ONE_DAMAGE)])],
);

/// "You gain 3 life", on an Arcane instant.
static GAIN: CardDef = card(
    "Test Gain",
    &[instant(&[Ability::spell().effect(&gain_life(you(), 3))])
        .subtypes(Subtypes::of(&[Subtype::Arcane]))],
);

/// "Whenever you cast an Arcane spell, you gain 1 life."
static HERALD: CardDef = card(
    "Test Herald",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Subtype(Subtype::Arcane),
        ))
        .effect(&gain_life(you(), 1))])],
);

/// "{0}: Test Pinger deals 1 damage to any target."
static PINGER: CardDef = card(
    "Test Pinger",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::activated(Cost::mana(ManaCost::NONE))
            .target(&TargetSpec::any_target())
            .effect(&ONE_DAMAGE)])],
);

static SOLDIER: CardDef = card(
    "Test Soldier Token",
    &[Face::EMPTY.types(Types::CREATURE).power_toughness(1, 1)],
);

/// "{0}: Create two hundred 1/1 creature tokens."
static MAKER: CardDef =
    CardDef {
        tokens: &[&SOLDIER],
        ..card(
            "Test Maker",
            &[Face::EMPTY
                .types(Types::ARTIFACT)
                .abilities(&[Ability::activated(Cost::mana(ManaCost::NONE))
                    .effect(&create_tokens(you(), &SOLDIER, 200))])],
        )
    };

/// "Whenever a creature enters, you gain 1 life."
static WARDEN: CardDef = card(
    "Test Warden",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::triggered(&Trigger::of(
            TriggerEvent::Enters,
            Subject::Another(creature()),
        ))
        .effect(&gain_life(you(), 1))])],
);

/// "Counter target activated or triggered ability."
static STIFLE: CardDef = card(
    "Test Stifle",
    &[instant(&[Ability::spell()
        .target(&TargetSpec::ability())
        .effect(&counter(target()))])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &ECHO, &SHOCK, &GAIN, &HERALD, &PINGER, &MAKER, &WARDEN, &STIFLE, &SOLDIER,
]);
const DECK: &Decklist = &[
    (30, LAND.name),
    (4, ECHO.name),
    (4, SHOCK.name),
    (4, GAIN.name),
    (4, HERALD.name),
    (4, PINGER.name),
    (4, MAKER.name),
    (4, WARDEN.name),
    (4, STIFLE.name),
];

const ME: Seat = Seat::P0;

/// `player` casts `name` from their hand, with priority.
fn cast(g: &mut Pod, player: Seat, name: &str) -> LargeSlot {
    let cards =
        g.s.zone(ZoneKey::Of(player, In::Library)) | g.s.zone(ZoneKey::Of(player, In::Hand));
    let spell = (crate::fixture_slots(cards))
        .find(|&slot| g.s.definition_name(&g.t, slot) == name)
        .expect("a card of that name");
    g.s.board().place(spell, In::Hand).unwrap();
    g.s.board().set_priority(player);
    let d = g.decide();
    let i = choice(
        &d,
        |opt| matches!(opt, Opt::Cast { slot, .. } if slot == spell),
    );
    g.answer(i);
    spell
}

fn choice(d: &Decision<Large>, wanted: impl Fn(Opt<Large>) -> bool) -> Choice {
    (0..d.len() as u16)
        .map(Choice)
        .find(|&i| d.candidates.option(i).is_some_and(&wanted))
        .unwrap_or_else(|| panic!("not offered in {d:?}"))
}

fn aim(g: &mut Pod, player: Seat) {
    let d = g.decide();
    assert_eq!(d.kind, DecisionKind::Target, "{d:?}");
    g.pick(&d, Opt::Player(player));
}

/// Passes until the spell on top of the stack asks something or has resolved.
fn resolve_top(g: &mut Pod) -> Decision<Large> {
    let before = g.s.stack().len();
    loop {
        let d = g.decide();
        if d.kind != DecisionKind::Priority || g.s.stack().len() != before {
            return d;
        }
        g.pick(&d, Opt::Pass);
    }
}

/// What the stack holds from `from` up: the name of a spell, or the kind of an ability.
fn stack_from(g: &Pod, from: usize) -> Vec<&'static str> {
    (g.s.stack().iter().skip(from))
        .map(|entry| match &entry.item {
            StackItem::Spell { .. } => {
                let slot = entry.spell().expect("a spell").slot;
                g.s.definition_name(&g.t, slot)
            }
            StackItem::Triggered { .. } => "triggered",
            StackItem::Activated { .. } => "activated",
        })
        .collect()
}

#[test]
fn spells_then_abilities_are_copied_each_in_the_order_chosen() {
    let mut g = Pod::of(&CARDS, DECK, 3);
    g.put(ME, HERALD.name);
    let pinger = g.put(ME, PINGER.name);
    let gain = cast(&mut g, ME, GAIN.name);
    g.activate(pinger);
    aim(&mut g, Seat::P2);
    cast(&mut g, ME, SHOCK.name);
    aim(&mut g, Seat::P2);
    // An opponent's spell gets no copy.
    cast(&mut g, Seat::P1, SHOCK.name);
    aim(&mut g, ME);
    cast(&mut g, ME, ECHO.name);
    let own = [
        "Test Gain",
        "triggered",
        "activated",
        "Test Shock",
        "Test Shock",
    ];
    assert_eq!(stack_from(&g, 0)[..5], own);

    let d = resolve_top(&mut g);
    assert_eq!((d.player, d.prompt.purpose), (ME, Purpose::CopyOrder));
    assert_eq!(d.len(), 2, "each player's own spells alone: {d:?}");
    g.answer(
        (0..2)
            .map(Choice)
            .find(|&i| d.candidates.object(i) == Some(gain))
            .expect("the first spell"),
    );
    // The one spell left asks no order, only its copy's new target.
    let d = g.decide();
    assert_eq!(d.prompt.purpose, Purpose::Retarget);
    g.pick(&d, Opt::Player(Seat::P1));
    // The abilities on the stack come from its top.
    let d = g.decide();
    assert_eq!((d.player, d.prompt.purpose), (ME, Purpose::CopyOrder));
    let offered: Vec<_> = (0..d.len() as u16)
        .filter_map(|i| d.candidates.option(Choice(i)))
        .collect();
    let (herald, ping) = (Opt::Ability(1), Opt::Ability(2));
    assert_eq!(offered, [ping, herald]);
    g.pick(&d, herald);
    let d = g.decide();
    assert_eq!(d.prompt.purpose, Purpose::Retarget);
    g.pick(&d, Opt::Player(Seat::P1));

    let d = g.decide();
    assert_eq!(d.kind, DecisionKind::Priority);
    let copies = ["Test Gain", "Test Shock", "triggered", "activated"];
    assert_eq!(stack_from(&g, 5), copies);
    g.settle();
    let life = [ME, Seat::P1, Seat::P2].map(|seat| g.s.player(seat).life());
    assert_eq!(life, [20 + 3 + 3 + 1 + 1 - 1, 18, 18]);
}

/// A new target that is one of two hundred alike triggers becomes an entry of its own, which moves
/// up the entries that are still to be copied.
#[test]
fn triggers_that_share_an_entry_are_each_copied_once() {
    let mut g = Pod::of(&CARDS, DECK, 3);
    g.put(ME, WARDEN.name);
    let maker = g.put(ME, MAKER.name);
    g.activate(maker);
    // The Maker's ability resolves, and the triggers take its place on the stack.
    while !matches!(g.s.stack()[0].item, StackItem::Triggered { .. }) {
        let d = g.decide();
        g.pick(&d, Opt::Pass);
        g.decide();
    }
    let counts = |g: &Pod| -> Vec<u64> {
        (g.s.stack().iter())
            .map(|entry| entry.batch.count())
            .collect()
    };
    assert_eq!(counts(&g), [200]);
    cast(&mut g, ME, STIFLE.name);
    g.decide();
    assert_eq!(counts(&g), [199, 1, 1]);
    cast(&mut g, ME, ECHO.name);
    let d = resolve_top(&mut g);
    // The copy of the Stifle counters another of the two hundred. The triggers are all alike, so
    // no order is asked.
    assert_eq!(d.prompt.purpose, Purpose::Retarget, "{d:?}");
    g.pick(&d, Opt::Ability(0));
    let d = g.decide();
    assert_eq!(d.kind, DecisionKind::Priority, "{d:?}");
    let now = counts(&g);
    assert_eq!(now[..5], [198, 1, 1, 1, 1]);
    assert_eq!(now[5..].iter().sum::<u64>(), 200);
    g.settle();
    assert_eq!(g.s.player(ME).life(), 20 + 200 - 2 + 200);
}

/// With nothing else on the stack there is nothing to copy, and the resolving spell isn't copied.
#[test]
fn the_resolving_spell_is_not_copied() {
    let mut g = Pod::of(&CARDS, DECK, 3);
    cast(&mut g, ME, ECHO.name);
    let d = resolve_top(&mut g);
    assert_eq!(d.kind, DecisionKind::Priority);
    assert!(g.s.stack().is_empty());
}
