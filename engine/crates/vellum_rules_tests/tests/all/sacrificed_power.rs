//! "As an additional cost to cast this spell, sacrifice any number of creatures", and an effect that
//! reads their total power: none may be sacrificed, and each counts with the power it last had.

use vellum_card::{Amount, CostPart, Effect, Filter, Players, mana};

use super::LAND;
use super::cast::{BEAR, Game, cast};
use crate::facade::card::{Ability, CardDef, Face, LayerSpec, Modification, Types};
use crate::facade::state::Zone;
use crate::facade::{CardTable, DecisionKind, Decklist, GameTable, Opt, Profile};
use vellum_card::effect::build::{permanents, yours};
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
            amount: Amount::TotalPowerPaid,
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

static CARDS: CardTable = CardTable::new(&[&LAND, &FEAST, &X_FEAST, &LORD, &BEAR]);
const DECK: &Decklist = &[
    (30, LAND.name),
    (2, FEAST.name),
    (2, LORD.name),
    (6, BEAR.name),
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
