//! "Counter target spell unless its controller discards their hand."

use vellum_card::effect::build::{controller_of, counter, gain_life, target};
use vellum_card::{
    Ability, CardDef, Cost, CostPart, Effect, Face, Filter, Place, Players, TargetKind, TargetSpec,
    Types,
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

static CARDS: CardTable = CardTable::new(&[&LAND, &FILLER, &PERPLEXING]);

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
