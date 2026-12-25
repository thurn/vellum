//! Mana that triggers an ability or gives a spell a keyword as it is spent on that spell
//! ([`vellum_card::Rider`], see CR 106.6 and see CR 106.6a).

use vellum_card::effect::build::{copy_spell, draw, you};
use vellum_card::{
    AbilityIx, AlsoPays, Duration, ManaColor, ManaRestriction, Modification, Objects, Rider,
    ZoneSet,
};

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::card::{Ability, CardDef, Face, Keywords, ManaCost, ManaSet, Trigger, Types};
use crate::facade::filter::Filter;
use crate::facade::ids::Slot;
use crate::facade::mana;
use crate::facade::replacement::event::Sink;
use crate::facade::state::Zone;
use crate::facade::zone::Place;
use crate::facade::{CardTable, DecisionKind, Decklist, Opt, Profile};

static COPIES: ManaRestriction = ManaRestriction {
    cast: Filter::Any,
    from: ZoneSet::ALL,
    also: AlsoPays::Everything,
    rider: Some(Rider::Triggers {
        spells: Filter::Types(Types::SORCERY),
        ability: AbilityIx::new(1),
    }),
};

/// "{T}: Add {R}. When that mana is spent to cast a sorcery spell, copy that spell and you may
/// choose new targets for the copy."
static LENS: CardDef = vellum_card::card(
    "Test Lens",
    &[Face::EMPTY
        .cost(ManaCost::generic(5))
        .types(Types::ARTIFACT)
        .abilities(&[
            Ability::tap_for_mana(ManaSet::one(ManaColor::Red)).spent_only(&COPIES),
            Ability::triggered(&Trigger::REFLEXIVE).effect(&copy_spell(Objects::TriggeredOn)),
        ])],
);

static HASTENS: ManaRestriction = ManaRestriction {
    cast: Filter::Any,
    from: ZoneSet::ALL,
    also: AlsoPays::Everything,
    rider: Some(Rider::Gains {
        spells: Filter::Types(Types::CREATURE),
        modifications: &[Modification::AddKeywords(Keywords::HASTE)],
        duration: Duration::EndOfTurn,
    }),
};

/// "{T}: Add {R}. If that mana is spent on a creature spell, it gains haste until end of turn."
static ORB: CardDef = vellum_card::card(
    "Test Orb",
    &[Face::EMPTY
        .cost(ManaCost::generic(3))
        .types(Types::ARTIFACT)
        .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Red)).spent_only(&HASTENS)])],
);

static SORCERY: CardDef = vellum_card::card(
    "Test Two Mana Sorcery",
    &[Face::EMPTY
        .cost(ManaCost::generic(2))
        .types(Types::SORCERY)
        .abilities(&[Ability::spell()])],
);

static CREATURE: CardDef = vellum_card::card(
    "Test Creature",
    &[Face {
        cost: ManaCost::generic(1),
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static DRAWS: ManaRestriction = ManaRestriction {
    cast: Filter::Any,
    from: ZoneSet::ALL,
    also: AlsoPays::Everything,
    rider: Some(Rider::WheneverCast {
        spells: Filter::Types(Types::SORCERY),
        ability: AbilityIx::new(1),
    }),
};

/// "{T}: Add {R}. Whenever you cast a sorcery spell using mana produced by this artifact, draw a
/// card."
static FORGE: CardDef = vellum_card::card(
    "Test Forge",
    &[Face::EMPTY
        .cost(ManaCost::generic(5))
        .types(Types::ARTIFACT)
        .abilities(&[
            Ability::tap_for_mana(ManaSet::one(ManaColor::Red)).spent_only(&DRAWS),
            Ability::triggered(&Trigger::REFLEXIVE).effect(&draw(you(), 1)),
        ])],
);

/// "{T}: Add {R}. {T}: Add {G}{G}." and the Forge's trigger, which only the first of its mana
/// abilities names.
static TWIN: CardDef = vellum_card::card(
    "Test Twin Forge",
    &[Face::EMPTY
        .cost(ManaCost::generic(5))
        .types(Types::ARTIFACT)
        .abilities(&[
            Ability::tap_for_mana(ManaSet::one(ManaColor::Red)).spent_only(&DRAWS),
            Ability::triggered(&Trigger::REFLEXIVE).effect(&draw(you(), 1)),
            Ability::tap_for_mana(ManaSet::of(ManaColor::Green, 2)),
        ])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &LENS, &ORB, &SORCERY, &CREATURE, &FORGE, &TWIN]);

const DECK: &Decklist = &[
    (20, LAND.name),
    (4, LENS.name),
    (4, ORB.name),
    (4, SORCERY.name),
    (4, CREATURE.name),
    (4, FORGE.name),
    (4, TWIN.name),
];

fn game() -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.main(g.me);
    g
}

/// Casts the sorcery, answering a question which payment to make with the one at `choice`, and says
/// how many payments were offered and how many copies of it the triggers above it make.
fn copies_made(g: &mut Game, sorcery: Slot, choice: u8) -> (usize, usize) {
    g.pick(cast(sorcery));
    let d = g.current();
    let mut offered = 1;
    if d.kind == DecisionKind::PaymentPlan {
        offered = d.len();
        g.pick(Opt::Plan(choice));
        g.current();
    }
    (offered, g.s.stack().len() - 1)
}

/// Each mana spent triggers its own ability (see CR 106.6a), so a payment with two such mana is
/// another choice than one with a single one, and the first offered is the one that copies most.
#[test]
fn a_payment_with_more_mana_that_copies_is_another_choice() {
    for (choice, copies) in [(0, 2), (1, 1)] {
        let mut g = game();
        let me = g.me;
        g.give(me, LENS.name, Zone::Battlefield);
        g.give(me, LENS.name, Zone::Battlefield);
        g.give(me, LAND.name, Zone::Battlefield);
        let sorcery = g.give(me, SORCERY.name, Zone::Hand);
        assert_eq!(copies_made(&mut g, sorcery, choice), (2, copies));
    }
}

/// The ability triggers whether or not the permanent that made the mana is still there (see
/// CR 113.7a).
#[test]
fn mana_copies_the_spell_after_its_source_has_left() {
    let mut g = game();
    let me = g.me;
    let lens = g.give(me, LENS.name, Zone::Battlefield);
    g.give(me, LAND.name, Zone::Battlefield);
    let sorcery = g.give(me, SORCERY.name, Zone::Hand);
    g.current();
    let permanent = g.s.permanent_at(lens).unwrap();
    mana::activate(&mut g.s, &g.t, &mut Sink::off(), permanent, ManaColor::Red).unwrap();
    g.s.move_object(&mut g.x.events, lens, Zone::Exile, Place::Top)
        .unwrap();
    assert_eq!(copies_made(&mut g, sorcery, 0), (1, 1));
}

/// The keyword follows the spell onto the battlefield (see CR 400.7a). Mana from another
/// source gives none.
#[test]
fn a_creature_spell_paid_with_the_mana_has_haste_this_turn() {
    for (source, hasty) in [(ORB.name, true), (LAND.name, false)] {
        let mut g = game();
        let me = g.me;
        g.give(me, source, Zone::Battlefield);
        let creature = g.give(me, CREATURE.name, Zone::Hand);
        g.pick(cast(creature));
        g.pass_both();
        g.current();
        assert_eq!(g.s.object(creature).zone(), Zone::Battlefield);
        assert_eq!(
            g.s.derived(creature).keywords.contains(Keywords::HASTE),
            hasty,
            "{source}"
        );
    }
}

/// "Whenever you cast ... using mana produced by this" is an ability of the permanent, not one the
/// mana makes, so it does not trigger once the permanent has left (see CR 113.7a).
#[test]
fn a_permanent_that_has_left_has_no_ability_to_trigger_as_its_mana_is_spent() {
    for (leaves, triggers) in [(false, 1), (true, 0)] {
        let mut g = game();
        let me = g.me;
        let forge = g.give(me, FORGE.name, Zone::Battlefield);
        g.give(me, LAND.name, Zone::Battlefield);
        let sorcery = g.give(me, SORCERY.name, Zone::Hand);
        g.current();
        let permanent = g.s.permanent_at(forge).unwrap();
        mana::activate(&mut g.s, &g.t, &mut Sink::off(), permanent, ManaColor::Red).unwrap();
        if leaves {
            g.s.move_object(&mut g.x.events, forge, Zone::Exile, Place::Top)
                .unwrap();
        }
        assert_eq!(copies_made(&mut g, sorcery, 0), (1, triggers));
    }
}

/// Each of two such permanents has the ability, and each has its own mana spent on the spell.
#[test]
fn two_permanents_whose_mana_casts_a_spell_each_trigger() {
    let mut g = game();
    let me = g.me;
    g.give(me, FORGE.name, Zone::Battlefield);
    g.give(me, FORGE.name, Zone::Battlefield);
    let sorcery = g.give(me, SORCERY.name, Zone::Hand);
    assert_eq!(copies_made(&mut g, sorcery, 0), (1, 2));
}

/// Of two such permanents, only the one that made the mana spent on the spell triggers, once,
/// though it made both mana and with an ability that its trigger does not name.
#[test]
fn only_the_permanent_that_made_the_mana_triggers() {
    for tapped in [0, 1] {
        let mut g = game();
        let me = g.me;
        let twins = [TWIN.name; 2].map(|name| g.give(me, name, Zone::Battlefield));
        let sorcery = g.give(me, SORCERY.name, Zone::Hand);
        g.current();
        let maker = g.s.permanent_at(twins[tapped]).unwrap();
        mana::activate(&mut g.s, &g.t, &mut Sink::off(), maker, ManaColor::Green).unwrap();
        // Another payment taps the other permanent too: the first spends the floating mana.
        let (_, triggers) = copies_made(&mut g, sorcery, 0);
        assert_eq!(triggers, 1);
        let triggered = g.s.stack().last().unwrap().object();
        assert_eq!(triggered, Some(g.s.object_ref(twins[tapped])));
        assert!(!g.s.object(twins[1 - tapped]).is_tapped());
    }
}

/// Mana that its permanent made triggers nothing on a spell the ability is not about.
#[test]
fn other_mana_of_the_permanent_triggers_nothing_on_another_spell() {
    let mut g = game();
    let me = g.me;
    let twin = g.give(me, TWIN.name, Zone::Battlefield);
    let creature = g.give(me, CREATURE.name, Zone::Hand);
    g.current();
    let maker = g.s.permanent_at(twin).unwrap();
    mana::activate(&mut g.s, &g.t, &mut Sink::off(), maker, ManaColor::Green).unwrap();
    assert_eq!(copies_made(&mut g, creature, 0), (1, 0));
}
