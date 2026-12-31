//! "[This creature] can't be the target of Aura spells."
//! ([`Governed::CantBeTargetedBySpells`] of a subtype): the spells of its own controller, a card cast
//! with bestow and a copy included. An Aura that is moved targets nothing.

use vellum_card::effect::build::{copy_spell, destroy, target};
use vellum_card::{
    Ability, CardDef, CastingOption, Castings, Cost, Effect, Face, FaceIx, Filter, Governed,
    LayerSpec, ManaCost, Modification, ObjectAbility, Objects, Players, RuleChange, Subtype,
    Subtypes, TargetKind, TargetSpec, Types, When,
};

use super::super::LAND;
use super::super::cast::{Game, cast, index_of};
use super::{ANY_CREATURE, CREATURE, aim, card, cast_at, creature};
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, DecisionKind, Opt, Profile};

static NO_AURAS: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::CantBeTargetedBySpells {
        objects: Objects::This,
        spells: Filter::Subtype(Subtype::Aura),
    },
    when: When::Never,
};

static SHIELDED: CardDef = card(
    "Test Aura Shield",
    &Face {
        abilities: &[Ability::rule_change(&NO_AURAS)],
        ..CREATURE
    },
);
static PLAIN: CardDef = card("Test Unshielded From Auras", &CREATURE);

static PUMP: LayerSpec = LayerSpec {
    affected: Objects::AttachedTo,
    condition: None,
    modifications: &[Modification::ModifyPt(1, 1)],
};

/// "Enchant creature. Enchanted creature gets +1/+1."
static AURA: CardDef = card(
    "Test Shield Aura",
    &Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .subtypes(Subtypes::of(&[Subtype::Aura]))
        .abilities(&[
            Ability::spell().target(&TargetSpec::creature()),
            Ability::static_ability(&PUMP),
        ]),
);

/// A creature with "Bestow {0}" and "Enchanted creature gets +1/+1."
const BESTOWER_FACE: Face = Face {
    name: "Test Shield Bestower",
    casting: &[CastingOption::bestow(ManaCost::NONE)],
    abilities: &[Ability::static_ability(&PUMP)],
    ..CREATURE
};
static BESTOWER: CardDef = vellum_card::card(
    "Test Shield Bestower",
    &[BESTOWER_FACE, BESTOWER_FACE.bestowed()],
);

/// An Aura on the battlefield: "{0}: Tap target creature."
static TAPPER: CardDef = card(
    "Test Shield Tapper",
    &Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::ENCHANTMENT)
        .subtypes(Subtypes::of(&[Subtype::Aura]))
        .abilities(&[
            Ability::spell().target(&TargetSpec::creature()),
            Ability::activated(Cost::NONE)
                .target(&ANY_CREATURE)
                .effect(&Effect::Tap(target())),
        ]),
);

/// "Destroy target creature."
static KILL: CardDef = card(
    "Test Shield Kill",
    &Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .target(&ANY_CREATURE)
            .effect(&destroy(target()))],
        has_mana_cost: true,
        ..Face::EMPTY
    },
);

/// "Copy target spell. You may choose new targets for the copy."
static COPY: CardDef = card(
    "Test Shield Copy",
    &Face {
        types: Types::INSTANT,
        abilities: &[Ability::spell()
            .target(&TargetSpec::one(TargetKind::Spell, Filter::Any))
            .effect(&copy_spell(target()))],
        has_mana_cost: true,
        ..Face::EMPTY
    },
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &SHIELDED, &PLAIN, &AURA, &BESTOWER, &TAPPER, &KILL, &COPY,
]);

fn game() -> Game {
    Game::with(
        &CARDS,
        &[
            (12, LAND.name),
            (2, SHIELDED.name),
            (2, PLAIN.name),
            (1, AURA.name),
            (1, BESTOWER.name),
            (1, TAPPER.name),
            (1, KILL.name),
            (1, COPY.name),
        ],
        Profile::EXACT,
    )
}

fn offers(g: &mut Game, option: Opt) -> bool {
    let d = g.current();
    index_of(&d, option).is_some()
}

fn bestowed(slot: Slot) -> Opt {
    Opt::cast(slot, FaceIx::BESTOWED, Castings::only(0))
}

#[test]
fn neither_players_aura_spell_can_target_it_and_another_spell_can() {
    for own in [true, false] {
        let mut g = game();
        let (me, them) = (g.me, g.them);
        let shielded = creature(&mut g, if own { me } else { them }, &SHIELDED);
        let aura = g.give(me, AURA.name, Zone::Hand);
        let bestower = g.give(me, BESTOWER.name, Zone::Hand);
        let kill = g.give(me, KILL.name, Zone::Hand);
        assert!(!offers(&mut g, cast(aura)), "it is the only creature");
        assert!(!offers(&mut g, bestowed(bestower)));
        assert!(
            offers(&mut g, cast(bestower)),
            "a creature spell has no target"
        );
        cast_at(&mut g, kill, shielded);
        g.pass_both();
        assert_eq!(g.s.object(shielded).zone(), Zone::Graveyard);
    }
}

#[test]
fn a_creature_beside_it_is_the_only_target_of_an_aura_spell() {
    let mut g = game();
    let me = g.me;
    creature(&mut g, me, &SHIELDED);
    let plain = creature(&mut g, me, &PLAIN);
    let bestower = g.give(me, BESTOWER.name, Zone::Hand);
    g.pick(bestowed(bestower));
    aim(&mut g, plain);
    g.pass_both();
    assert_eq!(g.s.object(bestower).attached_to(), Some(plain));
}

#[test]
fn a_copy_of_an_aura_spell_cannot_choose_it() {
    let mut g = game();
    let me = g.me;
    let first = creature(&mut g, me, &PLAIN);
    let second = creature(&mut g, me, &PLAIN);
    let shielded = creature(&mut g, me, &SHIELDED);
    let aura = g.give(me, AURA.name, Zone::Hand);
    let copy = g.give(me, COPY.name, Zone::Hand);
    cast_at(&mut g, aura, first);
    g.pick(cast(copy));
    g.pass_both();
    let d = g.current();
    assert_ne!(d.kind, DecisionKind::Priority, "{d:?}");
    assert!(index_of(&d, Opt::Object(second)).is_some());
    assert!(index_of(&d, Opt::Object(shielded)).is_none());
}

#[test]
fn an_aura_moved_onto_it_stays_and_its_ability_can_target_it() {
    let mut g = game();
    let me = g.me;
    let shielded = creature(&mut g, me, &SHIELDED);
    let tapper = g.give(me, TAPPER.name, Zone::Battlefield);
    g.s.board().attach(tapper, shielded);
    g.pick(Opt::Activate {
        slot: tapper,
        ability: ObjectAbility::own(1),
    });
    aim(&mut g, shielded);
    g.pass_both();
    assert!(g.s.object(shielded).is_tapped());
    assert_eq!(g.s.object(tapper).attached_to(), Some(shielded));
}
