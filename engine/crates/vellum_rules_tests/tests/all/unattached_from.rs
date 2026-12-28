//! What the permanent an Equipment was unattached from was as a cost was paid (see
//! [CR 602.2b]): "The remainder of the process for activating an ability is identical to the
//! process for casting a spell listed in rules 601.2b-i."
//!
//! [CR 602.2b]: https://yawgatog.com/resources/magic-rules/#R6022b

use super::LAND;
use super::cast::{BEAR, Game, cast};
use crate::facade::{CardTable, Decklist, Opt, Profile};
use vellum_card::effect::build::{granter, if_then, modify, sequence, target};
use vellum_card::{
    Ability, CardDef, Condition, Cost, CostPart, Duration, Face, Filter, LayerSpec, Modification,
    ObjectAbility, Objects, Players, Subtype, SubtypeWords, Subtypes, TargetSpec, Types, Zone,
};

/// "{T}, Unattach [this Equipment]: Target creature's controller gains control of [this
/// Equipment] unless it was unattached from a Ninja."
static THROW: [Ability; 1] = [Ability::activated(Cost::of_parts(&[
    CostPart::TAP,
    CostPart::unattach_granter(),
]))
.target(&TargetSpec::creature())
.effect(&sequence(&[if_then(
    Condition::Not(&Condition::UnattachedFrom(&Filter::Subtype(Subtype::Ninja))),
    &modify(
        granter(),
        &[Modification::ControlBy(&Players::ControllerOf(target()))],
        Duration::Indefinite,
    ),
)]))];

static STAR: CardDef = vellum_card::definition::card(
    "Test Star",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        })],
        grants: &THROW,
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static NINJA: CardDef = vellum_card::definition::card(
    "Test Ninja",
    &[Face {
        types: Types::CREATURE,
        subtypes: SubtypeWords::new(Subtypes::of(&[Subtype::Ninja])),
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Target creature loses all creature types until end of turn."
static FORGET: CardDef = vellum_card::definition::card(
    "Test Forgetting",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::LoseCreatureTypes],
                Duration::EndOfTurn,
            ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Target creature gains all creature types until end of turn."
static LEARN: CardDef = vellum_card::definition::card(
    "Test Learning",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::AddEveryCreatureType],
                Duration::EndOfTurn,
            ))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// Throws the Star from a `thrower`, changes the thrower's creature types with `spell` while the
/// ability is on the stack, and says whether the thrower's controller still controls the Star
/// once both have resolved.
fn keeps_the_star(thrower: &CardDef, spell: &CardDef) -> bool {
    static CARDS: CardTable = CardTable::new(&[&LAND, &BEAR, &NINJA, &STAR, &FORGET, &LEARN]);
    const DECK: &Decklist = &[
        (20, LAND.name),
        (4, BEAR.name),
        (4, NINJA.name),
        (4, STAR.name),
        (4, FORGET.name),
        (4, LEARN.name),
    ];
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let creature = g.give(g.me, thrower.name, Zone::Battlefield);
    let victim = g.give(g.them, BEAR.name, Zone::Battlefield);
    let star = g.give(g.me, STAR.name, Zone::Battlefield);
    let spell = g.give(g.me, spell.name, Zone::Hand);
    g.s.board().attach(star, creature);
    g.pick(Opt::Activate {
        slot: creature,
        ability: ObjectAbility::Granted(0),
    });
    g.pick_object(victim);
    g.pick(cast(spell));
    g.pick_object(creature);
    while !g.s.stack().is_empty() {
        g.pass_both();
    }
    g.s.controller(star) == g.me
}

#[test]
fn a_ninja_as_the_cost_was_paid_keeps_the_equipment_though_it_stops_being_one() {
    assert!(keeps_the_star(&NINJA, &FORGET));
}

#[test]
fn no_ninja_as_the_cost_was_paid_gives_the_equipment_away_though_it_becomes_one() {
    assert!(!keeps_the_star(&BEAR, &LEARN));
}
