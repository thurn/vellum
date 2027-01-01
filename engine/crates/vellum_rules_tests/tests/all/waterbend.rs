//! Waterbending for a spell cast by a permission that says so (CR 701.67b): an artifact or a
//! creature pays for the generic mana of the waterbend cost alone, before or after the spell's
//! own delve and convoke pay for theirs.

use vellum_card::ManaColor;
use vellum_card::prelude::*;
use vellum_card::trigger::{Act, Acts};

use super::LAND;
use super::cast::{Game, cast};
use super::restricted_product::{ELF, LEY, SCHOLAR};
use crate::facade::ids::{Seat, Slot};
use crate::facade::{CardTable, Choice, DecisionKind, Decklist, Opt, Payment, PlayerSet, Profile};

const EXILED: Objects = Objects::All {
    zone: Zone::Exile,
    filter: Filter::Any,
};
const WATERBEND: CastTerms = CastTerms::PLAIN.waterbending_mana_value();

const fn sorcery(abilities: &'static [Ability]) -> Face {
    Face {
        types: Types::SORCERY,
        abilities,
        has_mana_cost: true,
        ..Face::EMPTY
    }
}
static PERMIT: CardDef = card(
    "Test Permit",
    &[sorcery(&[Ability::spell().effect(&permit_cast(
        you(),
        EXILED,
        Duration::EndOfTurn,
        WATERBEND,
    ))])],
);
/// The same, for {1} more.
static TAXED: CardDef = card(
    "Test Taxed Permit",
    &[sorcery(&[Ability::spell().effect(&permit_cast(
        you(),
        EXILED,
        Duration::EndOfTurn,
        WATERBEND.costing_more(1),
    ))])],
);
/// Mana value 4, with delve.
static DELVES: CardDef = card(
    "Test Delve",
    &[Face {
        cost: ManaCost::new(3, [0, 1, 0, 0, 0, 0]),
        keywords: Keywords::DELVE,
        ..sorcery(&[Ability::spell().effect(&gain_life(you(), 1))])
    }],
);
/// Mana value 3, with convoke.
static CONVOKES: CardDef = card(
    "Test Convoke",
    &[Face {
        cost: ManaCost::new(1, [0, 0, 0, 2, 0, 0]),
        keywords: Keywords::CONVOKE,
        ..sorcery(&[Ability::spell().effect(&gain_life(you(), 1))])
    }],
);
/// Mana value 2, with no way of its own to pay.
static TWO: CardDef = card(
    "Test Two",
    &[Face {
        cost: ManaCost::generic(2),
        ..sorcery(&[Ability::spell().effect(&gain_life(you(), 1))])
    }],
);
static GOBLIN: CardDef = card(
    "Test Goblin",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
static ROCK: CardDef = card(
    "Test Rock",
    &[Face {
        types: Types::ARTIFACT,
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
/// "Whenever you waterbend, you gain 5 life."
static BENDER: CardDef = card(
    "Test Bender",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::triggered(&Trigger::player_acts(
            Players::You,
            Acts::of(Act::Waterbends),
        ))
        .effect(&gain_life(you(), 5))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
/// "You gain 1 life unless you waterbend {2}."
static UNLESS: CardDef = card(
    "Test Unless",
    &[sorcery(&[Ability::spell().effect(&unless(
        &gain_life(you(), 1),
        you(),
        Cost::of(ManaCost::generic(2), &[CostPart::waterbend(2)]),
    ))])],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &PERMIT, &TAXED, &DELVES, &CONVOKES, &GOBLIN, &ROCK, &BENDER, &UNLESS,
]);
const DECK: &Decklist = &[
    (24, "Test Land"),
    (1, "Test Permit"),
    (1, "Test Taxed Permit"),
    (1, "Test Delve"),
    (1, "Test Convoke"),
    (6, "Test Goblin"),
    (6, "Test Rock"),
    (1, "Test Bender"),
    (1, "Test Unless"),
];

/// A game in my main phase with `spell` in exile, castable by `permit`, and these permanents.
fn exiled(permit: &str, spell: &str, goblins: usize, rocks: usize, lands: usize) -> (Game, Slot) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let slot = g.give(g.me, spell, Zone::Exile);
    let grant = g.give(g.me, permit, Zone::Hand);
    g.pick(cast(grant));
    g.pass_both();
    for (name, count) in [
        (GOBLIN.name, goblins),
        (ROCK.name, rocks),
        (LAND.name, lands),
    ] {
        for _ in 0..count {
            g.give(g.me, name, Zone::Battlefield);
        }
    }
    g.main(g.me);
    (g, slot)
}

/// Casts `spell`, exiling or tapping one more object at each choice while one is offered.
fn cast_with_objects(g: &mut Game, spell: Slot) {
    g.pick(cast(spell));
    loop {
        let d = g.current();
        if d.kind == DecisionKind::Priority {
            return;
        }
        let object = (0..d.len())
            .map(|i| Choice(i as u16))
            .find(|&c| matches!(d.candidates.option(c), Some(Opt::Object(_))));
        g.choose(object.unwrap_or(Choice(0)));
    }
}

fn untapped(g: &Game) -> usize {
    g.s.battlefield()
        .iter()
        .filter(|&&slot| !g.s.object(slot).is_tapped())
        .count()
}

#[test]
fn delve_waterbending_and_mana_pay_together() {
    let (mut g, spell) = exiled(PERMIT.name, DELVES.name, 1, 1, 0);
    // The permit's own card is in the graveyard, and pays 1 of the 4.
    assert!(!g.offers_cast(spell), "three of the four are there");
    g.give(g.me, LAND.name, Zone::Battlefield);
    g.main(g.me);
    assert!(g.offers_cast(spell));
    cast_with_objects(&mut g, spell);
    assert_eq!(g.s.stack().len(), 1);
    assert_eq!(untapped(&g), 0);
}

#[test]
fn convoke_pays_the_tax_waterbending_cannot() {
    // {3} by waterbending and {1} more: four artifacts leave the tax unpaid.
    let (mut g, spell) = exiled(TAXED.name, CONVOKES.name, 0, 4, 0);
    assert!(!g.offers_cast(spell));

    let (mut g, spell) = exiled(TAXED.name, CONVOKES.name, 1, 3, 0);
    assert!(g.offers_cast(spell), "the creature convokes for the tax");
    g.pick(cast(spell));
    // The artifacts pay the waterbend cost: tapping the creature for it would leave the tax.
    while g.current().kind != DecisionKind::Priority {
        let d = g.current();
        g.choose(Choice((d.len() - 1) as u16));
    }
    assert_eq!(g.s.stack().len(), 1);
    assert_eq!(untapped(&g), 0);
}

#[test]
fn the_permission_waives_the_mana_cost_and_needs_all_of_the_mana_value() {
    let (mut g, spell) = exiled(PERMIT.name, CONVOKES.name, 0, 2, 0);
    assert!(!g.offers_cast(spell));
    let (mut g, spell) = exiled(PERMIT.name, CONVOKES.name, 0, 3, 0);
    assert!(g.offers_cast(spell), "no red mana is needed");
    cast_with_objects(&mut g, spell);
    assert_eq!(untapped(&g), 0);
}

#[test]
fn paying_a_waterbend_cost_triggers_once_however_it_is_paid() {
    // The exiled spell, paid by three taps: 5 life for the act and 1 from the spell.
    let (mut g, spell) = exiled(PERMIT.name, CONVOKES.name, 0, 3, 0);
    g.give(g.me, BENDER.name, Zone::Battlefield);
    g.main(g.me);
    let before = g.s.player(g.me).life();
    cast_with_objects(&mut g, spell);
    assert_eq!(g.s.stack().len(), 2, "the trigger is above the spell");
    g.pass_both();
    g.pass_both();
    assert_eq!(g.s.player(g.me).life(), before + 6);

    // The cost of an "unless", paid as the spell resolves with mana alone.
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let spell = g.give(g.me, UNLESS.name, Zone::Hand);
    for name in [BENDER.name, LAND.name, LAND.name] {
        g.give(g.me, name, Zone::Battlefield);
    }
    g.main(g.me);
    let before = g.s.player(g.me).life();
    g.pick(cast(spell));
    g.pass_both();
    g.pick(Opt::Yes);
    while g.current().kind != DecisionKind::Priority {
        g.choose(Choice(0));
    }
    assert_eq!(g.s.stack().len(), 1, "the trigger");
    g.pass_both();
    assert_eq!(g.s.player(g.me).life(), before + 5);
}

/// A permanent whose other mana ability is restricted mana of several terms, printed or granted,
/// still taps for its ordinary one while a waterbend cost is paid, whether by an effect that
/// resolves or for a spell being cast.
#[test]
fn a_planned_ability_does_not_hide_the_ordinary_one() {
    static CARDS: CardTable =
        CardTable::new(&[&LAND, &UNLESS, &PERMIT, &TWO, &SCHOLAR, &LEY, &ELF]);
    let deck = [&LAND, &UNLESS, &PERMIT, &TWO, &SCHOLAR, &LEY, &ELF].map(|card| (8, card.name));
    for (source, grant) in [(&SCHOLAR, None), (&ELF, Some(&LEY))] {
        for casts in [false, true] {
            let mut profile = Profile {
                payment: Payment::Manual,
                ..Profile::EXACT
            };
            profile.taps_mana = PlayerSet::only(Seat::P0);
            let mut g = Game::with(&CARDS, &deck, profile);
            assert_eq!(g.me, Seat::P0);
            let spell = if casts {
                let spell = g.give(g.me, TWO.name, Zone::Exile);
                let permit = g.give(g.me, PERMIT.name, Zone::Hand);
                g.pick(cast(permit));
                g.pass_both();
                spell
            } else {
                g.give(g.me, UNLESS.name, Zone::Hand)
            };
            let slot = g.give(g.me, source.name, Zone::Battlefield);
            g.give(g.me, LAND.name, Zone::Battlefield);
            if let Some(grant) = grant {
                g.give(g.me, grant.name, Zone::Battlefield);
            }
            g.main(g.me);
            g.pick(cast(spell));
            if !casts {
                g.pass_both();
                g.pick(Opt::Yes);
            }
            g.pick(Opt::Mana {
                slot,
                color: ManaColor::Green,
            });
            // The rest of the cost is the land's. A cost paid as a spell resolves shows on
            // the battlefield once it is all paid.
            while g.current().kind != DecisionKind::Priority {
                g.choose(Choice(0));
            }
            assert!(g.s.object(slot).is_tapped(), "{} {casts}", source.name);
        }
    }
}
