//! "As an additional cost to cast this spell, sacrifice any number of creatures", and an effect that
//! reads their total power: none may be sacrificed, and each counts with the power it last had. And
//! "sacrifice any number of creatures with total power 5 or greater", which an effect offers.

use vellum_card::{
    Amount, Condition, Cost, CostPart, Effect, Filter, ManaCost, PaidAmount, Players, Purpose, mana,
};

use super::LAND;
use super::cast::{BEAR, Game, cast};
use crate::facade::card::{Ability, CardDef, Face, LayerSpec, Modification, Types};
use crate::facade::state::Zone;
use crate::facade::{CardTable, DecisionKind, Decklist, GameTable, Opt, Profile};
use vellum_card::effect::build::{gain_life, if_then, may_pay_cost, permanents, yours};
use vellum_kernel::format::Format;

/// {W} Instant. As an additional cost to cast this spell, sacrifice any number of creatures. You
/// gain life equal to the total power of the sacrificed creatures.
static FEAST: CardDef = feast("Test Feast", "{W}");
/// The same with an {X} in its cost, which the total would overwrite: the card table refuses it.
static X_FEAST: CardDef = feast("Test X Feast", "{X}{W}");

const fn feast(name: &'static str, cost: &'static str) -> CardDef {
    const FACE: Face = Face {
        types: Types::INSTANT,
        additional_cost: &[CostPart::sacrifice_any_number(Filter::Types(
            Types::CREATURE,
        ))],
        abilities: &[Ability::spell().effect(&Effect::GainLife {
            player: Players::You,
            amount: Amount::Paid(PaidAmount::TotalPowerPaid),
        })],
        has_mana_cost: true,
        ..Face::EMPTY
    };
    static CHEAP: [Face; 1] = [Face {
        cost: mana("{W}"),
        ..FACE
    }];
    static WITH_X: [Face; 1] = [Face {
        cost: mana("{X}{W}"),
        ..FACE
    }];
    vellum_card::definition::card(name, if cost.len() == 3 { &CHEAP } else { &WITH_X })
}

/// A 2/2 with "Creatures you control get +1/+1.", so a 3/3 itself.
static LORD: CardDef = vellum_card::definition::card(
    "Test Lord",
    &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        abilities: &[Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[Filter::Types(Types::CREATURE), yours()])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        })],
        ..Face::EMPTY
    }],
);

/// "You may sacrifice any number of creatures with total power 5 or greater. If you do, you gain 1
/// life."
static TOLL: CardDef = vellum_card::definition::card(
    "Test Toll",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell().effect(&Effect::Sequence(&[
            may_pay_cost(
                Players::You,
                Cost::of_parts(&[CostPart::sacrifice_total_power(5)]),
            ),
            if_then(Condition::Did, &gain_life(Players::You, 1)),
        ]))],
        ..Face::EMPTY.cost(ManaCost::NONE)
    }],
);
static GIANT: CardDef = vellum_card::definition::card(
    "Test Giant",
    &[Face {
        types: Types::CREATURE,
        power: Some(5),
        toughness: Some(1),
        ..Face::EMPTY
    }],
);
static WEAKLING: CardDef = vellum_card::definition::card(
    "Test Weakling",
    &[Face {
        types: Types::CREATURE,
        power: Some(-2),
        toughness: Some(4),
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &FEAST, &X_FEAST, &LORD, &BEAR, &TOLL, &GIANT, &WEAKLING,
]);
const DECK: &Decklist = &[
    (30, LAND.name),
    (2, FEAST.name),
    (2, LORD.name),
    (6, BEAR.name),
    (1, TOLL.name),
    (1, GIANT.name),
    (1, WEAKLING.name),
];

/// Casts the spell with a lord and a bear on the battlefield, sacrifices the first `n` of them, and
/// resolves it: the life gained.
fn gained(n: usize) -> i64 {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.give(g.me, LAND.name, Zone::Battlefield);
    let creatures = [LORD.name, BEAR.name].map(|name| g.give(g.me, name, Zone::Battlefield));
    let feast = g.give(g.me, FEAST.name, Zone::Hand);
    let before = i64::from(g.s.player(g.me).life());
    g.pick(cast(feast));
    for (i, &creature) in creatures.iter().enumerate() {
        if i == n {
            g.pick(Opt::Done);
            break;
        }
        g.pick(Opt::Object(creature));
    }
    assert_eq!(g.current().kind, DecisionKind::Priority);
    let gone = creatures.map(|slot| zone_is(&g, slot, Zone::Graveyard));
    assert_eq!(gone, [n > 0, n > 1]);
    g.pass_both();
    i64::from(g.s.player(g.me).life()) - before
}

fn zone_is(g: &Game, slot: crate::facade::ids::Slot, zone: Zone) -> bool {
    g.s.object(slot).zone() == zone
}

/// Both leave at once, so the lord's bonus still counts for the bear.
#[test]
fn the_powers_are_those_the_creatures_had_together() {
    assert_eq!(gained(0), 0);
    assert_eq!(gained(1), 3);
    assert_eq!(gained(2), 6);
}

#[test]
fn with_no_creature_the_spell_asks_nothing_and_reads_0() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    g.give(g.me, LAND.name, Zone::Battlefield);
    let feast = g.give(g.me, FEAST.name, Zone::Hand);
    let before = g.s.player(g.me).life();
    g.pick(cast(feast));
    assert!(zone_is(&g, feast, Zone::Stack));
    assert_eq!(g.current().kind, DecisionKind::Priority);
    g.pass_both();
    assert_eq!(g.s.player(g.me).life(), before);
}

#[test]
fn a_spell_with_an_x_of_its_own_cannot_keep_the_total() {
    let deck: &Decklist = &[(39, LAND.name), (1, X_FEAST.name)];
    assert!(GameTable::new(Format::CONSTRUCTED, &CARDS, [deck, deck]).is_err());
}

/// Resolves the Toll with `creatures` on the battlefield: the game at the question, if there is one,
/// and their slots.
fn tolled<const N: usize>(creatures: [&str; N]) -> (Game, [crate::facade::ids::Slot; N]) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let slots = creatures.map(|name| g.give(g.me, name, Zone::Battlefield));
    // No creature of another player's pays.
    g.give(g.them, LORD.name, Zone::Battlefield);
    crate::facade::rederive(&mut g.s, &g.t).unwrap();
    let toll = g.give(g.me, TOLL.name, Zone::Hand);
    g.pick(cast(toll));
    g.pass_both();
    (g, slots)
}

/// What the question offers, which asks for a total power of 5.
fn offers(g: &mut Game) -> Vec<Opt> {
    let d = g.current();
    assert_eq!(d.kind, DecisionKind::ChooseUpTo);
    assert_eq!(d.prompt.purpose, Purpose::SacrificeByPower);
    assert_eq!((d.player, d.prompt.count), (g.me, 5));
    d.candidates.options().collect()
}

/// Whether the payer gained life for paying, with nothing left to ask.
fn paid(g: &mut Game) -> bool {
    assert_eq!(g.current().kind, DecisionKind::Priority);
    g.s.player(g.me).life() == 21
}

#[test]
fn a_total_power_out_of_reach_asks_nothing() {
    let (mut g, [bear, weakling]) = tolled([BEAR.name, WEAKLING.name]);
    assert!(!paid(&mut g));
    assert!(
        [bear, weakling]
            .iter()
            .all(|&slot| zone_is(&g, slot, Zone::Battlefield))
    );
}

#[test]
fn declining_sacrifices_nothing() {
    let (mut g, [giant]) = tolled([GIANT.name]);
    assert_eq!(offers(&mut g), [Opt::Object(giant), Opt::Done]);
    g.pick(Opt::Done);
    assert!(!paid(&mut g));
    assert!(zone_is(&g, giant, Zone::Battlefield));
}

/// More than enough may be given up, and the end is offered only at the start and once the total is
/// reached: with the Bear picked, only the Giant is left, which is taken unasked.
#[test]
fn the_payment_may_end_once_the_total_is_reached() {
    for all in [false, true] {
        let (mut g, [bear, giant]) = tolled([BEAR.name, GIANT.name]);
        g.pick(Opt::Object(bear));
        assert!(paid(&mut g));
        assert!(zone_is(&g, giant, Zone::Graveyard));
        let (mut g, [bear, giant]) = tolled([BEAR.name, GIANT.name]);
        g.pick(Opt::Object(giant));
        assert_eq!(offers(&mut g), [Opt::Object(bear), Opt::Done]);
        g.pick(if all { Opt::Object(bear) } else { Opt::Done });
        assert!(paid(&mut g));
        assert!(zone_is(&g, giant, Zone::Graveyard));
        assert_eq!(zone_is(&g, bear, Zone::Graveyard), all);
    }
}

/// A creature with -2 power takes 2 off the total, so it is offered only while the others make up
/// for it.
#[test]
fn a_negative_power_lowers_the_total() {
    let (mut g, [giant, _]) = tolled([GIANT.name, WEAKLING.name]);
    assert_eq!(offers(&mut g), [Opt::Object(giant), Opt::Done]);
    g.pick(Opt::Object(giant));
    // The Giant alone is enough, and the other would undo that, so nothing is left to ask.
    assert!(paid(&mut g));
    let (mut g, [giant, bear, weakling]) = tolled([GIANT.name, BEAR.name, WEAKLING.name]);
    g.pick(Opt::Object(weakling));
    let rest = offers(&mut g);
    assert!(!rest.contains(&Opt::Done), "{rest:?}");
    // The Bear has to follow, which nobody is asked.
    g.pick(Opt::Object(giant));
    assert!(paid(&mut g));
    assert!(
        [giant, bear, weakling]
            .iter()
            .all(|&slot| zone_is(&g, slot, Zone::Graveyard))
    );
}

/// The creatures leave together, so the bonus that one gives the other counts.
#[test]
fn the_powers_are_added_up_before_any_creature_leaves() {
    let (mut g, [lord, bear]) = tolled([LORD.name, BEAR.name]);
    g.pick(Opt::Object(lord));
    assert!(paid(&mut g));
    assert!(
        [lord, bear]
            .iter()
            .all(|&slot| zone_is(&g, slot, Zone::Graveyard))
    );
}
