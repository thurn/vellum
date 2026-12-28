//! Tests for [`Filter::HasMorph`], [`Governed::MorphCost`], and [`Governed::CycleCards`],
//! driven through decisions with test-only cards.

use vellum_card::prelude::{
    Ability, CardDef, CastingOption, Cost, Face, Filter, Governed, LayerSpec, ManaCost,
    Modification, Objects, Players, RuleChange, Subtype, TargetSpec, Types, When, card, gain_life,
    target, turn_face_down, typecycling_search, you,
};

use super::LAND;
use super::cast::{Game, cast, index_of, object_index};
use crate::facade::card::FaceIx;
use crate::facade::ids::{Seat, Slot};
use crate::facade::state::{Memo, Zone};
use crate::facade::{CardTable, Choice, Decision, Opt, Profile};

static MORPH_CREATURE: CardDef = card(
    "Test Morph Creature",
    &[Face {
        types: Types::CREATURE,
        cost: ManaCost::generic(1),
        power: Some(2),
        toughness: Some(2),
        casting: &[CastingOption::Morph(Cost::mana(ManaCost::NONE))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static MEGAMORPH_CREATURE: CardDef = card(
    "Test Megamorph Creature",
    &[Face {
        types: Types::CREATURE,
        cost: ManaCost::generic(1),
        power: Some(2),
        toughness: Some(2),
        casting: &[CastingOption::Megamorph(Cost::mana(ManaCost::generic(1)))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static DISGUISE_CREATURE: CardDef = card(
    "Test Disguise Creature",
    &[Face {
        types: Types::CREATURE,
        cost: ManaCost::generic(1),
        power: Some(2),
        toughness: Some(2),
        casting: &[CastingOption::Disguise(Cost::mana(ManaCost::generic(1)))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static PLAIN_CREATURE: CardDef = card(
    "Test Plain Creature",
    &[Face {
        types: Types::CREATURE,
        cost: ManaCost::generic(1),
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Turn target creature with a morph ability face down."
static TURN_DOWN_MORPH: CardDef = card(
    "Test Turn Down Morph",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .target(&TargetSpec::permanent(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::HasMorph,
            ])))
            .effect(&turn_face_down(target()))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "All creatures lose all abilities."
static LOSE_ABILITIES: CardDef = card(
    "Test Lose Abilities",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::static_ability(&LayerSpec {
            affected: Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::Types(Types::CREATURE),
            },
            condition: None,
            modifications: &[Modification::LoseAllAbilities],
        })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "All morph costs cost {2} more."
static MORPH_TAX: CardDef = card(
    "Test Morph Tax",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(2),
        abilities: &[Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::MorphCost(ManaCost::generic(2)),
            when: When::AsUsual,
        })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "Players can't cycle cards."
static NO_CYCLING: CardDef = card(
    "Test No Cycling",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::CycleCards,
            when: When::Never,
        })],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CYCLER: CardDef = card(
    "Test Cycler",
    &[Face {
        types: Types::INSTANT,
        abilities: &[Ability::cycling(ManaCost::NONE)],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static LANDCYCLER: CardDef = card(
    "Test Landcycler",
    &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        abilities: &[Ability::typecycling(
            ManaCost::NONE,
            &typecycling_search(Filter::Subtype(Subtype::Plains)),
        )],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static ACTIVATED_PERMANENT: CardDef = card(
    "Test Activated Permanent",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::activated(Cost::mana(ManaCost::NONE)).effect(&gain_life(you(), 1))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &MORPH_CREATURE,
    &MEGAMORPH_CREATURE,
    &DISGUISE_CREATURE,
    &PLAIN_CREATURE,
    &TURN_DOWN_MORPH,
    &LOSE_ABILITIES,
    &MORPH_TAX,
    &NO_CYCLING,
    &CYCLER,
    &LANDCYCLER,
    &ACTIVATED_PERMANENT,
]);

fn game() -> Game {
    let deck = &[
        (16, LAND.name),
        (2, MORPH_CREATURE.name),
        (1, MEGAMORPH_CREATURE.name),
        (1, DISGUISE_CREATURE.name),
        (1, PLAIN_CREATURE.name),
        (2, TURN_DOWN_MORPH.name),
        (1, LOSE_ABILITIES.name),
        (2, MORPH_TAX.name),
        (1, NO_CYCLING.name),
        (2, CYCLER.name),
        (1, LANDCYCLER.name),
        (1, ACTIVATED_PERMANENT.name),
    ];
    let mut g = Game::with(&CARDS, deck, Profile::EXACT);
    let me = g.me;
    g.main(me);
    g
}

fn face_down(g: &mut Game, player: Seat, name: &str) -> Slot {
    let slot = g.give(player, name, Zone::Battlefield);
    g.s.board().set_face(slot, FaceIx::DOWN);
    g.s.board().remember(slot, Memo::Morphed).unwrap();
    let other = if player == g.me { g.them } else { g.me };
    g.s.forget(other, slot);
    slot
}

#[test]
fn has_morph_matches_morph_and_megamorph_but_not_disguise_face_down_or_abilityless() {
    let mut g = game();
    let me = g.me;
    let morph = g.give(me, MORPH_CREATURE.name, Zone::Battlefield);
    let megamorph = g.give(me, MEGAMORPH_CREATURE.name, Zone::Battlefield);
    let disguise = g.give(me, DISGUISE_CREATURE.name, Zone::Battlefield);
    let plain = g.give(me, PLAIN_CREATURE.name, Zone::Battlefield);
    let down = face_down(&mut g, me, MORPH_CREATURE.name);

    let spell = g.give(me, TURN_DOWN_MORPH.name, Zone::Hand);
    let d = g.decide();
    let ix = index_of(&d, cast(spell)).expect("can cast Turn Down Morph");
    g.choose(ix);

    let targets = g.current();
    assert!(object_index(&targets, morph).is_some());
    assert!(object_index(&targets, megamorph).is_some());
    assert!(object_index(&targets, disguise).is_none());
    assert!(object_index(&targets, plain).is_none());
    assert!(object_index(&targets, down).is_none());

    // Choose morph to finish the cast, then verify ability-less creatures can't be targeted.
    let pick = object_index(&targets, morph).unwrap();
    g.choose(pick);
    g.pass_both();
    assert_eq!(g.s.object(morph).face(), FaceIx::DOWN);

    g.give(me, LOSE_ABILITIES.name, Zone::Battlefield);
    let spell2 = g.give(me, TURN_DOWN_MORPH.name, Zone::Hand);
    let d2 = g.decide();
    assert!(
        index_of(&d2, cast(spell2)).is_none(),
        "megamorph creature lost all abilities so no legal target remains"
    );
}

#[test]
fn morph_cost_tax_increases_morph_and_megamorph_stacks_and_skips_disguise() {
    let mut g = game();
    let me = g.me;
    let morph = face_down(&mut g, me, MORPH_CREATURE.name);
    let disguise = face_down(&mut g, me, DISGUISE_CREATURE.name);
    g.give(me, MORPH_TAX.name, Zone::Battlefield);
    g.give(me, LAND.name, Zone::Battlefield);
    let d = g.decide();
    // Morph {0} + {2} = {2}: 1 mana is not enough, while Disguise {1} is unaffected.
    assert!(index_of(&d, Opt::TurnFaceUp(morph)).is_none());
    assert!(index_of(&d, Opt::TurnFaceUp(disguise)).is_some());

    // Add a 2nd land: now Morph {0} + {2} = {2} is affordable.
    g.give(me, LAND.name, Zone::Battlefield);
    let d = g.decide();
    assert!(index_of(&d, Opt::TurnFaceUp(morph)).is_some());

    // A second Morph Tax raises the total increase to {4}, so 2 mana is no longer enough.
    g.give(me, MORPH_TAX.name, Zone::Battlefield);
    let d = g.decide();
    assert!(index_of(&d, Opt::TurnFaceUp(morph)).is_none());

    // With 4 mana total, it becomes affordable again.
    g.give(me, LAND.name, Zone::Battlefield);
    g.give(me, LAND.name, Zone::Battlefield);
    let d = g.decide();
    assert!(index_of(&d, Opt::TurnFaceUp(morph)).is_some());
}

fn has_activate(d: &Decision, target: Slot) -> bool {
    (0..d.len()).any(|i| {
        matches!(
            d.candidates.option(Choice(i as u16)),
            Some(Opt::Activate { slot, .. }) if slot == target
        )
    })
}

#[test]
fn cycle_cards_ban_blocks_cycling_and_typecycling_but_keeps_other_activations() {
    let mut g = game();
    let me = g.me;
    let cycler = g.give(me, CYCLER.name, Zone::Hand);
    let landcycler = g.give(me, LANDCYCLER.name, Zone::Hand);
    let perm = g.give(me, ACTIVATED_PERMANENT.name, Zone::Battlefield);

    let d = g.decide();
    assert!(has_activate(&d, cycler));
    assert!(has_activate(&d, landcycler));
    assert!(has_activate(&d, perm));

    let _stabilizer = g.give(me, NO_CYCLING.name, Zone::Battlefield);
    let d = g.decide();
    assert!(!has_activate(&d, cycler));
    assert!(!has_activate(&d, landcycler));
    assert!(
        has_activate(&d, perm),
        "non-cycling activated abilities must remain legal"
    );

    // On opponent's turn, opponent also can't cycle.
    g.main(g.them);
    let opp_cycler = g.give(g.them, CYCLER.name, Zone::Hand);
    let d = g.decide();
    assert!(!has_activate(&d, opp_cycler));
}
