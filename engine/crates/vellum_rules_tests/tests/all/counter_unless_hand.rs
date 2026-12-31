//! "Counter target spell unless its controller discards their hand", or pays mana and life
//! together.

use vellum_card::effect::build::{controller_of, counter, gain_life, target};
use vellum_card::{
    Ability, CardDef, Cost, CostPart, Effect, Face, Filter, Place, Players, TargetKind, TargetSpec,
    Types, mana,
};

use super::LAND;
use super::cast::{Game, cast, index_of, object_index};
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, DecisionKind, Opt, Profile};

/// A free instant: "You gain 1 life."
static FILLER: CardDef = CardDef {
    name: "Test Hand Filler",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell().effect(&gain_life(Players::You, 1))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// A free instant: "Counter target spell unless its controller discards their hand."
static PERPLEXING: CardDef = CardDef {
    name: "Test Hand Counter",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .targeting(&[TargetSpec::one(TargetKind::Spell, Filter::Any)])
            .effect(&Effect::Unless {
                effect: &counter(target()),
                player: controller_of(target()),
                cost: Cost::part(&CostPart::DiscardHand),
            })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

/// A free instant: "Counter target spell unless its controller pays {1} and 1 life."
static TAXING: CardDef = CardDef {
    name: "Test Life Counter",
    shape: vellum_card::definition::Shape::Single,
    faces: &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .targeting(&[TargetSpec::one(TargetKind::Spell, Filter::Any)])
            .effect(&Effect::Unless {
                effect: &counter(target()),
                player: controller_of(target()),
                cost: Cost::of(mana("{1}"), &[CostPart::Life(1)]),
            })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
    tokens: &[],
};

static CARDS: CardTable = CardTable::new(&[&LAND, &FILLER, &PERPLEXING, &TAXING]);

/// The first player casts the filler spell holding `others` more cards, the second counters it,
/// and the question is answered `answer`. Returns the zones of the filler and of the others.
fn countered(others: usize, answer: Opt) -> (Zone, Vec<Zone>) {
    let mut g = Game::with(
        &CARDS,
        &[(10, LAND.name), (1, FILLER.name), (1, PERPLEXING.name)],
        Profile::EXACT,
    );
    let (me, them) = (g.me, g.them);
    let spell = g.give(me, FILLER.name, Zone::Hand);
    let held: Vec<Slot> = (0..others)
        .map(|_| g.give(me, LAND.name, Zone::Hand))
        .collect();
    let counterspell = g.give(them, PERPLEXING.name, Zone::Hand);
    g.pick(cast(spell));
    // With only lands left, the caster has nothing to do and passes silently.
    g.pick(cast(counterspell));
    // The only spell it may target is the filler.
    while g.current().kind != DecisionKind::Priority {
        let d = g.current();
        g.choose(object_index(&d, spell).unwrap_or(Choice(0)));
    }
    g.pass_both();
    let d = g.decide();
    assert_eq!(d.kind, DecisionKind::YesNo, "{d:?}");
    // The words come from these: a discard, of this many cards.
    assert_eq!(d.prompt.places[0], Place::Graveyard, "{d:?}");
    assert_eq!(usize::from(d.prompt.count), others, "{d:?}");
    g.choose(index_of(&d, answer).unwrap());
    let zone = |slot: Slot| g.s.object(slot).zone();
    (zone(spell), held.into_iter().map(zone).collect())
}

#[test]
fn discarding_the_hand_keeps_the_spell_on_the_stack() {
    let (spell, held) = countered(2, Opt::Yes);
    assert_eq!(spell, Zone::Stack);
    assert_eq!(held, [Zone::Graveyard; 2]);
}

#[test]
fn keeping_the_hand_lets_the_spell_be_countered() {
    let (spell, held) = countered(2, Opt::No);
    assert_eq!(spell, Zone::Graveyard);
    assert_eq!(held, [Zone::Hand; 2]);
}

#[test]
fn an_empty_hand_may_still_be_discarded() {
    assert_eq!(countered(0, Opt::Yes).0, Zone::Stack);
}

/// The first player, with `lands` untapped lands, casts the filler spell and the second counters
/// it for mana and life. Returns whether a question was asked (answered `answer`), the filler's
/// zone and the life the first player lost.
fn taxed(lands: usize, answer: Opt) -> (bool, Zone, i64) {
    let mut g = Game::with(
        &CARDS,
        &[(10, LAND.name), (1, FILLER.name), (1, TAXING.name)],
        Profile::EXACT,
    );
    let (me, them) = (g.me, g.them);
    for _ in 0..lands {
        g.give(me, LAND.name, Zone::Battlefield);
    }
    let spell = g.give(me, FILLER.name, Zone::Hand);
    let counterspell = g.give(them, TAXING.name, Zone::Hand);
    let before = i64::from(g.s.player(me).life());
    g.pick(cast(spell));
    g.pick(cast(counterspell));
    while g.current().kind != DecisionKind::Priority {
        let d = g.current();
        g.choose(object_index(&d, spell).unwrap_or(Choice(0)));
    }
    g.pass_both();
    let d = g.decide();
    let asked = d.kind == DecisionKind::YesNo;
    if asked {
        assert_eq!(d.prompt.cost, mana("{1}"), "{d:?}");
        assert_eq!(d.prompt.count, 1, "{d:?}");
        g.choose(index_of(&d, answer).unwrap());
    }
    let lost = before - i64::from(g.s.player(me).life());
    (asked, g.s.object(spell).zone(), lost)
}

#[test]
fn paying_mana_and_life_keeps_the_spell_on_the_stack() {
    assert_eq!(taxed(1, Opt::Yes), (true, Zone::Stack, 1));
}

#[test]
fn declining_or_lacking_the_mana_lets_the_spell_be_countered() {
    assert_eq!(taxed(1, Opt::No), (true, Zone::Graveyard, 0));
    assert_eq!(taxed(0, Opt::Yes), (false, Zone::Graveyard, 0));
}
