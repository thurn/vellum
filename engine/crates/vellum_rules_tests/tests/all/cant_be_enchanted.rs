//! "This token can't be enchanted." ([`PermanentRule::CantBeEnchanted`]): an Aura spell may target it
//! and the Aura doesn't stay, and an Aura on it as it gains the ability is put into its owner's
//! graveyard (see CR 704.5m).

use vellum_card::prelude::*;

use super::LAND;
use super::cast::{Game, cast};
use crate::facade::ids::Slot;
use crate::facade::replacement::event::Sink;
use crate::facade::state::Zone;
use crate::facade::zone::Place;
use crate::facade::{CardTable, Decklist, Profile};

const FREE: Face = Face {
    has_mana_cost: true,
    ..Face::EMPTY.cost(ManaCost::NONE)
};

static LONER: CardDef = card(
    "Test Loner",
    &[FREE
        .types(Types::CREATURE)
        .power_toughness(2, 2)
        .abilities(&[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::OfPermanents {
                permanents: Objects::This,
                rule: PermanentRule::CantBeEnchanted,
            },
            when: When::AsUsual,
        })])],
);
static PLAIN: CardDef = card(
    "Test Plain",
    &[FREE.types(Types::CREATURE).power_toughness(2, 2)],
);
/// "Enchant creature"
static CHARM: CardDef = card(
    "Test Charm",
    &[FREE
        .types(Types::ENCHANTMENT)
        .subtypes(Subtypes::of(&[Subtype::Aura]))
        .abilities(&[Ability::spell().target(&TargetSpec::creature())])],
);
/// "Creatures lose all abilities."
static DULL: CardDef = card(
    "Test Dull",
    &[FREE
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: permanents(creature()),
            condition: None,
            modifications: &[Modification::LoseAllAbilities],
        })])],
);

static CARDS: CardTable = CardTable::new(&[&LAND, &LONER, &PLAIN, &CHARM, &DULL]);
const DECK: &Decklist = &[
    (20, LAND.name),
    (2, LONER.name),
    (2, PLAIN.name),
    (4, CHARM.name),
    (2, DULL.name),
];

/// Casts an Aura at `host` and resolves it.
fn enchant(g: &mut Game, host: Slot) -> Slot {
    let charm = g.give(g.me, CHARM.name, Zone::Hand);
    g.pick(cast(charm));
    g.pick_object(host);
    g.pass_both();
    g.decide();
    charm
}

#[test]
fn an_aura_stays_only_while_it_has_lost_the_ability() {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let loner = g.give(g.me, LONER.name, Zone::Battlefield);
    let plain = g.give(g.me, PLAIN.name, Zone::Battlefield);
    // A creature to cast, so that its player always has something to do in the main phase.
    g.give(g.me, PLAIN.name, Zone::Hand);
    let refused = enchant(&mut g, loner);
    assert_eq!(g.s.object(refused).zone(), Zone::Graveyard);
    // The ability is about its own permanent alone.
    let beside = enchant(&mut g, plain);
    assert_eq!(g.s.object(beside).attached_to(), Some(plain));

    let dull = g.give(g.me, DULL.name, Zone::Battlefield);
    let charm = enchant(&mut g, loner);
    assert_eq!(g.s.object(charm).attached_to(), Some(loner));

    g.s.move_object(&mut Sink::off(), dull, Zone::Graveyard, Place::Top)
        .unwrap();
    // The next player to get priority finds the state-based action done (see CR 704.3).
    g.decide();
    assert_eq!(g.s.object(charm).zone(), Zone::Graveyard);
    assert_eq!(g.s.object(beside).attached_to(), Some(plain));
}
