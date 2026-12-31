//! Sticker kicker that a permanent gives the creature spells its controller casts ([CR 702.33h]):
//! which casts it adds, the ticket and the sticker of each payment, and what sees the spell kicked.
//!
//! [CR 702.33h]: https://yawgatog.com/resources/magic-rules/#R70233h

use vellum_card::prelude::*;
use vellum_card::{CardDef, ManaCost, StickerId};

use super::LAND;
use super::cast::Game;
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Profile};

const FREE: Face = Face::EMPTY.cost(ManaCost::NONE);

/// "Creature spells you cast have sticker kicker {0}."
static GIVER: CardDef = card(
    "Test Sticker Giver",
    &[FREE
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(
            &RuleChange::spells_have_sticker_kicker(creature(), ManaCost::NONE),
        )])],
);
const BODY: Face = FREE.types(Types::CREATURE).power_toughness(2, 2);
static BEAR: CardDef = card("Test Sticker Bear", &[BODY]);
/// "Kicker {0}. When this creature enters, if it was kicked, you gain 10 life."
static KICKER: CardDef = card(
    "Test Sticker Kicker",
    &[BODY
        .casting(&[CastingOption::Kicker {
            cost: ManaCost::NONE,
            min_x: 0,
            parts: &[],
        }])
        .abilities(&[
            when_enters(&gain_life(you(), 10)).only_if(&Condition::Paid(CastingKind::Kicker))
        ])],
);
const AURA_OR_BODY: Face = BODY.casting(&[CastingOption::bestow(ManaCost::NONE)]);
/// "Bestow {0}."
static BESTOWED: CardDef = card(
    "Test Sticker Bestow",
    &[AURA_OR_BODY, AURA_OR_BODY.bestowed()],
);
/// A creature that gives sticker kicker, as Wicker Picker does.
static LEADER: CardDef = card(
    "Test Sticker Leader",
    &[BODY.abilities(&[Ability::rule_change(
        &RuleChange::spells_have_sticker_kicker(creature(), ManaCost::NONE),
    )])],
);
/// "As an additional cost to cast this spell, sacrifice a creature."
static EATER: CardDef = card(
    "Test Sticker Eater",
    &[BODY.additional_cost(&[CostPart::sacrifice(creature())])],
);
/// "Copy target spell."
static COPIER: CardDef = card(
    "Test Sticker Copier",
    &[FREE.types(Types::INSTANT).abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&copy_spell(target()))])],
);
static SORCERY: CardDef = card(
    "Test Sticker Sorcery",
    &[FREE
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&gain_life(you(), 1))])],
);
/// "Whenever you cast a kicked spell, you gain life equal to the number of times that spell was
/// kicked."
static WATCHER: CardDef = card(
    "Test Sticker Watcher",
    &[FREE
        .types(Types::ENCHANTMENT)
        .abilities(&[
            Ability::triggered(&Trigger::casts(Players::You, Filter::WasKicked)).effect(
                &Effect::GainLife {
                    player: Players::You,
                    amount: Amount::Paid(PaidAmount::TimesKickedOf(Objects::TriggeredOn)),
                },
            ),
        ])],
);
/// "Whenever you cast a creature spell with power 5 or greater, you gain 1 life."
static POWER: CardDef = card(
    "Test Sticker Power",
    &[FREE
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::All(&[creature(), power_at_least(5)]),
        ))
        .effect(&gain_life(you(), 1))])],
);
/// "Players can't get counters."
static NO_COUNTERS: CardDef = card(
    "Test Sticker Solemnity",
    &[FREE
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::GetAnyCounters,
            when: When::Never,
        })])],
);
/// "Counter target spell."
static COUNTER: CardDef = card(
    "Test Sticker Counter",
    &[FREE.types(Types::INSTANT).abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&counter(target()))])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &GIVER,
    &BEAR,
    &KICKER,
    &SORCERY,
    &WATCHER,
    &POWER,
    &NO_COUNTERS,
    &COUNTER,
    &BESTOWED,
    &LEADER,
    &EATER,
    &COPIER,
]);
const DECK: &Decklist = &[
    (26, LAND.name),
    (6, GIVER.name),
    (10, BEAR.name),
    (4, KICKER.name),
    (4, SORCERY.name),
    (1, WATCHER.name),
    (1, POWER.name),
    (1, NO_COUNTERS.name),
    (3, COUNTER.name),
    (1, BESTOWED.name),
    (1, LEADER.name),
    (1, EATER.name),
    (1, COPIER.name),
];

/// Its powers and toughnesses are 1/4 for two tickets and 5/3 for three.
const SHEET: SheetId = SheetId::new(1);
const ART: u8 = 3;
const OTHER_ART: u8 = 4;
const SMALL: u8 = 8;
const LARGE: u8 = 9;

const ONE: Castings = Castings::only(0);
const TWO: Castings = Castings::only(0).with(1);

/// A game in which I control `mine` and play with `sheets` sheets.
fn game(mine: &[&CardDef], sheets: u8) -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    for def in mine {
        g.give(g.me, def.name, Zone::Battlefield);
    }
    let me = g.me;
    if sheets > 0 {
        g.t.register_sheets(me, &[SHEET]);
    }
    for _ in 0..sheets {
        g.s.give_sheet(me, SHEET).unwrap();
    }
    g
}

/// The options that each way to cast `slot` offered now pays for, in order.
fn ways(g: &mut Game, slot: Slot) -> Vec<Castings> {
    let d = g.current();
    let mut found: Vec<_> = (0..d.len())
        .filter_map(|i| match d.candidates.option(Choice::at(i)) {
            Some(Opt::Cast { slot: of, how }) if of == slot => Some(how.costs()),
            _ => None,
        })
        .collect();
    found.sort_by_key(|costs| costs.bits());
    found
}

fn begin(g: &mut Game, slot: Slot, costs: Castings) {
    g.pick(Opt::cast(slot, FaceIx::FRONT, costs));
}

/// Whether the open question is which sticker to put on `spell`.
fn asks(g: &mut Game, spell: Slot) -> bool {
    let d = g.current();
    d.prompt.purpose == Purpose::ChooseSticker && d.about.contains(spell)
}

fn choose(g: &mut Game, slot: u8) {
    let sticker = StickerId { sheet: 0, slot };
    g.pick(Opt::Number(Purpose::sticker_option(sticker)));
}

fn on(g: &Game, slot: Slot) -> Vec<u8> {
    (g.s.stickers(slot).iter())
        .map(|placed| placed.id.slot)
        .collect()
}

fn tickets(g: &Game) -> i64 {
    i64::from(g.s.player_counters_of(g.me, CounterKind::Ticket))
}

fn life(g: &Game) -> i16 {
    g.s.player(g.me).life()
}

fn finish(g: &mut Game) {
    while !g.s.stack().is_empty() {
        g.pass_both();
    }
}

#[test]
fn each_giver_offers_one_more_payment_for_a_creature_spell_of_its_controller() {
    for (givers, offered) in [
        (0, vec![Castings::NONE]),
        (1, vec![Castings::NONE, ONE]),
        (2, vec![Castings::NONE, ONE, TWO]),
    ] {
        let mut g = game(&vec![&GIVER; givers], 1);
        let spell = g.give(g.me, BEAR.name, Zone::Hand);
        assert_eq!(ways(&mut g, spell), offered, "{givers} givers");
    }
    let mut g = game(&[&GIVER], 1);
    let sorcery = g.give(g.me, SORCERY.name, Zone::Hand);
    assert_eq!(ways(&mut g, sorcery), [Castings::NONE]);

    let mut g = game(&[&GIVER], 1);
    let theirs = g.give(g.them, BEAR.name, Zone::Hand);
    g.main(g.them);
    assert_eq!(ways(&mut g, theirs), [Castings::NONE]);
}

/// See CR 702.103b: a spell cast bestowed is an Aura spell and no creature spell.
#[test]
fn a_spell_cast_bestowed_is_offered_none() {
    let mut g = game(&[&GIVER, &BEAR], 1);
    let spell = g.give(g.me, BESTOWED.name, Zone::Hand);
    let d = g.current();
    let casts: Vec<_> = (d.candidates.options())
        .filter_map(|opt| match opt {
            Opt::Cast { slot, how } if slot == spell => Some(how.parts()),
            _ => None,
        })
        .collect();
    let of = |face: FaceIx| casts.iter().filter(|cast| cast.0 == face).count();
    assert_eq!(of(FaceIx::FRONT), 2, "without and with sticker kicker");
    assert_eq!(casts.len(), 3, "one more, bestowed: {casts:?}");
}

/// The ticket of the second payment is there for its own sticker, beside the first's.
#[test]
fn two_grants_are_paid_for_and_stickered_separately() {
    let mut g = game(&[&GIVER, &GIVER], 1);
    let spell = g.give(g.me, BEAR.name, Zone::Hand);
    begin(&mut g, spell, TWO);
    assert!(asks(&mut g, spell));
    assert_eq!(tickets(&g), 1);
    let small = Opt::Number(Purpose::sticker_option(StickerId {
        sheet: 0,
        slot: SMALL,
    }));
    let costs_two = |g: &mut Game| g.current().candidates.options().any(|opt| opt == small);
    assert!(!costs_two(&mut g), "it costs two tickets");
    choose(&mut g, ART);

    assert!(asks(&mut g, spell));
    assert_eq!(tickets(&g), 2);
    assert!(costs_two(&mut g));
    choose(&mut g, SMALL);
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert_eq!((tickets(&g), on(&g, spell)), (0, vec![ART, SMALL]));

    finish(&mut g);
    assert_eq!(g.s.object(spell).zone(), Zone::Battlefield);
    assert_eq!(on(&g, spell), [ART, SMALL]);
    assert_eq!((g.s.power(&g.t, spell), g.s.toughness(&g.t, spell)), (1, 4));
}

/// "You may put a sticker on this spell": the ticket is kept without one.
#[test]
fn the_ticket_is_kept_when_no_sticker_is_put_on_the_spell() {
    let mut g = game(&[&GIVER], 1);
    let spell = g.give(g.me, BEAR.name, Zone::Hand);
    begin(&mut g, spell, ONE);
    g.pick(Opt::Number(Purpose::NO_STICKER));
    assert_eq!((tickets(&g), on(&g, spell)), (1, vec![]));

    // A player with no sheets is asked nothing.
    let mut g = game(&[&GIVER], 0);
    let spell = g.give(g.me, BEAR.name, Zone::Hand);
    begin(&mut g, spell, ONE);
    assert_eq!(g.current().kind, DecisionKind::Priority);
    assert_eq!((tickets(&g), g.s.stack().len()), (1, 1));
}

/// See CR 702.33e: a spell's own abilities refer only to the kicker printed with them. Whatever asks
/// about the spell from outside counts every kicker cost paid (see CR 702.33d).
#[test]
fn a_printed_kicker_is_independent_and_others_see_every_payment() {
    let printed = ONE;
    let granted = Castings::only(1);
    let all = Castings::only(0).with(1).with(2);
    for (costs, stickers, gained) in [
        (Castings::NONE, 0, 0),
        (printed, 0, 1 + 10),
        (granted, 1, 1),
        (all, 2, 3 + 10),
    ] {
        let mut g = game(&[&GIVER, &GIVER, &WATCHER], 1);
        let spell = g.give(g.me, KICKER.name, Zone::Hand);
        let before = life(&g);
        begin(&mut g, spell, costs);
        for slot in [ART, OTHER_ART].into_iter().take(stickers) {
            assert!(asks(&mut g, spell));
            choose(&mut g, slot);
        }
        assert_eq!(tickets(&g), i64::try_from(stickers).unwrap());
        finish(&mut g);
        assert_eq!(life(&g) - before, gained, "{costs:?}");
    }
}

/// See CR 601.2h and CR 601.2i: the sticker is on the spell before it becomes cast.
#[test]
fn what_triggers_on_the_cast_sees_the_sticker() {
    for (sticker, gained) in [(ART, 0), (LARGE, 1)] {
        let mut g = game(&[&GIVER, &POWER], 1);
        let me = g.me;
        g.s.add_player_counters(me, CounterKind::Ticket, 2).unwrap();
        let spell = g.give(g.me, BEAR.name, Zone::Hand);
        let before = life(&g);
        begin(&mut g, spell, ONE);
        choose(&mut g, sticker);
        finish(&mut g);
        assert_eq!(life(&g) - before, gained);
    }
}

/// See CR 123.5: stickers are retained as the object moves to a public zone.
#[test]
fn a_countered_spell_keeps_its_sticker_in_the_graveyard() {
    let mut g = game(&[&GIVER], 1);
    let spell = g.give(g.me, BEAR.name, Zone::Hand);
    let answer = g.give(g.me, COUNTER.name, Zone::Hand);
    begin(&mut g, spell, ONE);
    choose(&mut g, ART);
    begin(&mut g, answer, Castings::NONE);
    if g.current().kind == DecisionKind::Target {
        g.pick_object(spell);
    }
    finish(&mut g);
    assert_eq!(g.s.object(spell).zone(), Zone::Graveyard);
    assert_eq!(on(&g, spell), [ART]);
}

/// See CR 118.3: the ticket counter is part of the cost.
#[test]
fn a_player_who_cant_get_counters_cant_pay_sticker_kicker() {
    let mut g = game(&[&GIVER, &NO_COUNTERS], 1);
    let spell = g.give(g.me, BEAR.name, Zone::Hand);
    assert_eq!(ways(&mut g, spell), [Castings::NONE]);
}

/// See CR 601.2f: the total cost is locked in before it is paid, so a giver sacrificed for the spell
/// leaves the ticket and the sticker still to pay, and the spell kicked.
#[test]
fn a_giver_sacrificed_for_the_spell_still_gives_the_ticket_and_the_sticker() {
    let mut g = game(&[&LEADER, &WATCHER], 1);
    let spell = g.give(g.me, EATER.name, Zone::Hand);
    let before = life(&g);
    begin(&mut g, spell, ONE);
    assert!(asks(&mut g, spell));
    let names = |g: &Game, name| {
        (g.s.battlefield().iter())
            .filter(|&&slot| g.s.definition_name(&g.t, slot) == name)
            .count()
    };
    assert_eq!(names(&g, LEADER.name), 0, "it was sacrificed first");
    choose(&mut g, ART);
    finish(&mut g);
    assert_eq!((tickets(&g), on(&g, spell)), (1, vec![ART]));
    assert_eq!(life(&g) - before, 1, "the spell was kicked once");
}

/// See CR 123.1: "Changes to an object from stickers are not part of its copiable values."
#[test]
fn a_copy_of_the_spell_is_kicked_and_has_no_sticker() {
    let mut g = game(&[&GIVER], 1);
    let spell = g.give(g.me, BEAR.name, Zone::Hand);
    let copier = g.give(g.me, COPIER.name, Zone::Hand);
    begin(&mut g, spell, ONE);
    choose(&mut g, ART);
    begin(&mut g, copier, Castings::NONE);
    if g.current().kind == DecisionKind::Target {
        g.pick_object(spell);
    }
    g.pass_both();
    let copy = (g.s.stack().iter())
        .filter_map(vellum_kernel::state::StackEntry::spell)
        .map(|object| object.slot)
        .find(|&slot| slot != spell)
        .expect("the copy is on the stack");
    assert!(g.s.is_kicked_spell(&g.t, copy));
    assert_eq!((on(&g, copy), on(&g, spell)), (vec![], vec![ART]));
    assert_eq!(tickets(&g), 1, "the copy was not cast");
}

/// See CR 123.6b: the caster controls the spell, so they choose where the words go, before the next
/// payment is asked about. The permanent keeps the name.
#[test]
fn the_words_of_a_name_sticker_are_placed_while_the_spell_is_cast() {
    const NAME: u8 = 0;
    let mut g = game(&[&GIVER, &GIVER], 1);
    let spell = g.give(g.me, BEAR.name, Zone::Hand);
    begin(&mut g, spell, TWO);
    choose(&mut g, NAME);
    let d = g.current();
    assert_eq!((d.player, d.prompt.purpose), (g.me, Purpose::NamePosition));
    // Before "Test", after it, after "Sticker" and after "Bear".
    assert_eq!(d.len(), 4);
    g.pick(Opt::Number(3));
    assert!(asks(&mut g, spell), "the second payment");
    choose(&mut g, ART);
    assert_eq!(
        g.s.stickered_name(&g.t, spell),
        Some("Test Sticker Bear Eldrazi")
    );
    finish(&mut g);
    assert_eq!(g.s.object(spell).zone(), Zone::Battlefield);
    assert_eq!(
        g.s.stickered_name(&g.t, spell),
        Some("Test Sticker Bear Eldrazi")
    );
}
