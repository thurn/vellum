//! Protection from a quality that is no color and no card type with a bit in the layer results
//! (see CR 702.16a), such as multicolored, monocolored, a mana value, players and the colors of
//! objects. It is printed, given by a static ability, or given by a resolving effect, and acts
//! alike on damage, enchanting and equipping, blocking and targeting (see CR 702.16b to CR
//! 702.16f).

use vellum_card::effect::build::{modify, permanents, target, this};
use vellum_card::filter::stat::{mana_value_at_least, mana_value_odd};
use vellum_card::{
    Ability, Amount, CardDef, Colors, Cost, Duration, Effect, Face, LayerSpec, Modification,
    ObjectAbility, Objects, Players, Protection, Recipients, SparedAuras, Subtype, SubtypeWords,
    Subtypes, TargetKind, TargetSpec, Trigger, Types, mana,
};

use super::LAND;
use super::cast::{Game, cast, object_index};
use crate::facade::actions::attach;
use crate::facade::filter::Filter;
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, DecisionKind, Opt, Profile};

const CREATURE: Filter = Filter::Types(Types::CREATURE);
const ANY_CREATURE: &[TargetSpec] = &[TargetSpec::one(TargetKind::Permanent, CREATURE)];
const GOLD: Colors = Colors::WHITE.union(Colors::BLUE);

/// "Deals 1 damage to each creature."
static TO_EACH: Effect = Effect::DealDamage {
    to: Recipients::Permanents(permanents(CREATURE)),
    amount: Amount::Fixed(1),
};

/// "Deals 1 damage to target creature."
static TO_TARGET: Effect = Effect::DealDamage {
    to: Recipients::Permanents(target()),
    amount: Amount::Fixed(1),
};

const fn card(name: &'static str, faces: &'static [Face]) -> CardDef {
    CardDef {
        name,
        shape: vellum_card::definition::Shape::Single,
        faces,
        tokens: &[],
    }
}

const fn face(types: Types, colors: Colors, abilities: &'static [Ability]) -> Face {
    Face {
        types,
        colors,
        abilities,
        has_mana_cost: true,
        ..Face::EMPTY
    }
}

/// A 2/4 creature with `abilities`.
const fn creature(colors: Colors, abilities: &'static [Ability]) -> Face {
    Face {
        power: Some(2),
        toughness: Some(4),
        ..face(Types::CREATURE, colors, abilities)
    }
}

const fn gives(affected: Objects, modifications: &'static [Modification]) -> LayerSpec {
    LayerSpec {
        affected,
        condition: None,
        modifications,
    }
}

/// "Protection from multicolored."
static WARY: CardDef = card(
    "Test Wary",
    &[creature(
        Colors::NONE,
        &[Ability::static_ability(&gives(
            this(),
            &[Modification::AddProtection(Protection::MULTICOLORED)],
        ))],
    )],
);

/// "Protection from mana value 3 or greater."
static HUMBLE: CardDef = card(
    "Test Humble",
    &[creature(
        Colors::NONE,
        &[Ability::static_ability(&gives(
            this(),
            &[Modification::AddProtection(Protection::From(
                &mana_value_at_least(3),
            ))],
        ))],
    )],
);

/// "Protection from odd mana values."
static EVEN_HANDED: CardDef = card(
    "Test Even-Handed",
    &[creature(
        Colors::NONE,
        &[Ability::static_ability(&gives(
            this(),
            &[Modification::AddProtection(Protection::From(
                &mana_value_odd(),
            ))],
        ))],
    )],
);

/// "This creature has protection from each color among permanents you control."
static SHRINE: CardDef = card(
    "Test Shrine",
    &[creature(
        Colors::NONE,
        &[Ability::static_ability(&gives(
            this(),
            &[Modification::AddProtection(Protection::ColorsOf(
                &permanents(Filter::Whose(&Players::You)),
            ))],
        ))],
    )],
);

const PINGS: &[Ability] = &[
    Ability::activated(Cost::NONE)
        .targeting(ANY_CREATURE)
        .effect(&TO_TARGET),
    Ability::activated(Cost::NONE).effect(&TO_EACH),
];

static PLAIN: CardDef = card("Test Plain", &[creature(Colors::NONE, &[])]);
static WHITE: CardDef = card("Test White", &[creature(Colors::WHITE, PINGS)]);

const fn costing(cost: &str) -> Face {
    Face {
        cost: mana(cost),
        ..creature(Colors::NONE, &[])
    }
}

static TWO: CardDef = card("Test Two", &[costing("{2}")]);
static THREE: CardDef = card("Test Three", &[costing("{3}")]);
static GILDED: CardDef = card("Test Gilded", &[creature(GOLD, PINGS)]);

const fn attachment(
    types: Types,
    colors: Colors,
    subtype: Subtype,
    own: &'static [Ability],
) -> Face {
    Face {
        subtypes: SubtypeWords::new(Subtypes::of(&[subtype])),
        ..face(types, colors, own)
    }
}

const ENCHANT: Ability = Ability::spell().targeting(ANY_CREATURE);

static GOLD_AURA: CardDef = card(
    "Test Gold Aura",
    &[attachment(
        Types::ENCHANTMENT,
        GOLD,
        Subtype::Aura,
        &[ENCHANT],
    )],
);

static GOLD_GEAR: CardDef = card(
    "Test Gold Gear",
    &[attachment(Types::ARTIFACT, GOLD, Subtype::Equipment, &[])],
);

/// "Enchanted creature has protection from white. This effect doesn't remove this Aura."
static WARD: CardDef = card(
    "Test Ward",
    &[attachment(
        Types::ENCHANTMENT,
        Colors::WHITE,
        Subtype::Aura,
        &[
            ENCHANT,
            Ability::static_ability(&gives(
                Objects::AttachedTo,
                &[Modification::AddProtection(Protection::Sparing(
                    &Protection::Colors(Colors::WHITE),
                    SparedAuras::This,
                ))],
            )),
        ],
    )],
);

/// "Creatures you control have protection from multicolored."
static BANNER: CardDef = card(
    "Test Banner",
    &[face(
        Types::ENCHANTMENT,
        Colors::NONE,
        &[Ability::static_ability(&gives(
            permanents(Filter::All(&[CREATURE, Filter::Whose(&Players::You)])),
            &[Modification::AddProtection(Protection::MULTICOLORED)],
        ))],
    )],
);

/// "Target creature gains protection from each of your opponents until end of turn."
static RESCUE: CardDef = card(
    "Test Rescue",
    &[face(
        Types::INSTANT,
        Colors::NONE,
        &[Ability::spell().targeting(ANY_CREATURE).effect(&modify(
            target(),
            &[Modification::AddProtection(Protection::YOUR_OPPONENTS)],
            Duration::EndOfTurn,
        ))],
    )],
);

/// "{X}: This spell deals X damage to target creature."
static BLAZE: CardDef = card(
    "Test Blaze",
    &[Face {
        cost: mana("{X}"),
        ..face(
            Types::SORCERY,
            Colors::NONE,
            &[Ability::spell()
                .targeting(ANY_CREATURE)
                .effect(&Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::X,
                })],
        )
    }],
);

/// "Target creature loses all abilities until end of turn."
static HUSH: CardDef = card(
    "Test Hush",
    &[face(
        Types::INSTANT,
        Colors::NONE,
        &[Ability::spell().targeting(ANY_CREATURE).effect(&modify(
            target(),
            &[Modification::LoseAllAbilities],
            Duration::EndOfTurn,
        ))],
    )],
);

/// "When you cast this spell, it deals 1 damage to each creature." With {X} for its cost.
static FORERUNNER: CardDef = card(
    "Test Forerunner",
    &[Face {
        cost: mana("{X}"),
        ..face(
            Types::SORCERY,
            Colors::NONE,
            &[Ability::triggered(&Trigger::CAST)
                .on_the_stack()
                .effect(&TO_EACH)],
        )
    }],
);

/// "{X}: This spell deals 1 damage to each creature."
static STORM: CardDef = card(
    "Test Storm",
    &[Face {
        cost: mana("{X}"),
        ..face(
            Types::SORCERY,
            Colors::NONE,
            &[Ability::spell().effect(&TO_EACH)],
        )
    }],
);

/// A free instant: "Counter target spell."
static COUNTER: CardDef = card(
    "Test Counter",
    &[face(
        Types::INSTANT,
        Colors::NONE,
        &[Ability::spell()
            .target(&TargetSpec::spell())
            .effect(&Effect::Counter(target()))],
    )],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND,
    &WARY,
    &HUMBLE,
    &EVEN_HANDED,
    &SHRINE,
    &PLAIN,
    &TWO,
    &THREE,
    &WHITE,
    &GILDED,
    &GOLD_AURA,
    &GOLD_GEAR,
    &WARD,
    &BANNER,
    &RESCUE,
    &HUSH,
    &BLAZE,
    &FORERUNNER,
    &STORM,
    &COUNTER,
]);

fn game() -> Game {
    Game::with(
        &CARDS,
        &[
            (6, LAND.name),
            (1, WARY.name),
            (1, HUMBLE.name),
            (1, EVEN_HANDED.name),
            (1, SHRINE.name),
            (2, PLAIN.name),
            (1, TWO.name),
            (1, THREE.name),
            (2, WHITE.name),
            (2, GILDED.name),
            (1, GOLD_AURA.name),
            (1, GOLD_GEAR.name),
            (2, WARD.name),
            (1, BANNER.name),
            (2, RESCUE.name),
            (1, HUSH.name),
            (1, BLAZE.name),
            (1, FORERUNNER.name),
            (1, STORM.name),
            (1, COUNTER.name),
        ],
        Profile::EXACT,
    )
}

fn refresh(g: &mut Game) {
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
}

/// Whether `blocker` could block `attacker`, with the layer results current.
fn blockable(g: &mut Game, attacker: Slot, blocker: Slot) -> bool {
    refresh(g);
    let defender = g.s.controller(blocker);
    g.s.declare_attacker(g.s.permanent_at(attacker).unwrap(), defender);
    refresh(g);
    crate::facade::combat::can_block(&g.s, &g.t, blocker, attacker)
}

/// The objects the open decision offers.
fn offered(g: &mut Game) -> Vec<Slot> {
    let d = g.current();
    (0..d.len())
        .filter_map(|i| d.candidates.object(Choice(i as u16)))
        .collect()
}

/// Answers every decision with `at` where it is offered, else the first option, until the
/// player with priority could pass.
fn choose_target(g: &mut Game, at: Slot) {
    loop {
        let d = g.current();
        if d.kind == DecisionKind::Priority {
            return;
        }
        g.choose(object_index(&d, at).unwrap_or(Choice(0)));
    }
}

fn activate(g: &mut Game, slot: Slot, index: u8) {
    g.pick(Opt::Activate {
        slot,
        ability: ObjectAbility::own(index),
    });
}

/// Whether the first ability of `source` may target `at`, with another creature to choose.
fn may_target(g: &mut Game, source: Slot, at: Slot, other: Slot) -> bool {
    activate(g, source, 0);
    let targets = offered(g);
    assert!(targets.contains(&other), "the other creature is a target");
    let found = targets.contains(&at);
    choose_target(g, other);
    g.pass_both();
    found
}

/// The four parts of protection from multicolored, against a gold creature, Aura and Equipment,
/// for a creature that has it. A white creature has none of them.
fn check_each_part(g: &mut Game, safe: Slot) {
    let gold = g.give(g.them, GILDED.name, Zone::Battlefield);
    let white = g.give(g.them, WHITE.name, Zone::Battlefield);
    let aura = g.give(g.them, GOLD_AURA.name, Zone::Battlefield);
    let gear = g.give(g.me, GOLD_GEAR.name, Zone::Battlefield);
    let mine = g.give(g.me, GILDED.name, Zone::Battlefield);
    let my_white = g.give(g.me, WHITE.name, Zone::Battlefield);
    assert!(!blockable(g, safe, gold));
    assert!(blockable(g, safe, white));
    assert!(!attach::may_enchant(&g.s, &g.t, aura, safe));
    assert!(attach::may_enchant(&g.s, &g.t, aura, white));
    g.s.board().attach(gear, safe);
    refresh(g);
    assert!(!may_target(g, mine, safe, white));
    assert!(may_target(g, my_white, safe, white));
    assert_eq!(
        g.s.object(gear).attached_to(),
        None,
        "the Equipment became unattached"
    );
    let before = g.s.object(safe).damage();
    activate(g, mine, 1);
    g.pass_both();
    assert_eq!(g.s.object(safe).damage(), before, "a gold source's damage");
    activate(g, my_white, 1);
    g.pass_both();
    assert_eq!(g.s.object(safe).damage(), before + 1, "a white source's");
}

#[test]
fn printed_protection_from_multicolored_has_each_part() {
    let mut g = game();
    let wary = g.give(g.me, WARY.name, Zone::Battlefield);
    check_each_part(&mut g, wary);
}

#[test]
fn a_static_ability_gives_protection_from_multicolored_to_others() {
    let mut g = game();
    let plain = g.give(g.me, PLAIN.name, Zone::Battlefield);
    g.give(g.me, BANNER.name, Zone::Battlefield);
    refresh(&mut g);
    let gold = g.give(g.them, GILDED.name, Zone::Battlefield);
    let theirs = g.give(g.them, PLAIN.name, Zone::Battlefield);
    let mine = g.give(g.me, GILDED.name, Zone::Battlefield);
    assert!(!blockable(&mut g, plain, gold));
    assert!(blockable(&mut g, theirs, mine), "only yours have it");
}

/// "Your opponents" are those of the player whose effect it is, for as long as it lasts, and an
/// ability that player controls may still target the permanent.
#[test]
fn a_resolving_effect_gives_protection_from_your_opponents() {
    let mut g = game();
    let plain = g.give(g.me, PLAIN.name, Zone::Battlefield);
    let theirs = g.give(g.them, WHITE.name, Zone::Battlefield);
    let mine = g.give(g.me, WHITE.name, Zone::Battlefield);
    let rescue = g.give(g.me, RESCUE.name, Zone::Hand);
    assert!(blockable(&mut g, plain, theirs));
    g.pick(cast(rescue));
    choose_target(&mut g, plain);
    g.pass_both();
    assert!(!blockable(&mut g, plain, theirs));
    assert!(may_target(&mut g, mine, plain, theirs));
    let aura = g.give(g.them, GOLD_AURA.name, Zone::Battlefield);
    refresh(&mut g);
    assert!(!attach::may_enchant(&g.s, &g.t, aura, plain));

    // An effect that removes the abilities it has now removes the protection.
    let hush = g.give(g.me, HUSH.name, Zone::Hand);
    g.pick(cast(hush));
    choose_target(&mut g, plain);
    g.pass_both();
    assert!(blockable(&mut g, plain, theirs));
    let again = g.give(g.me, RESCUE.name, Zone::Hand);
    g.pick(cast(again));
    choose_target(&mut g, plain);
    g.pass_both();
    assert!(!blockable(&mut g, plain, theirs), "given after the loss");
}

#[test]
fn protection_from_a_mana_value_reads_the_source() {
    let mut g = game();
    let humble = g.give(g.me, HUMBLE.name, Zone::Battlefield);
    let two = g.give(g.them, TWO.name, Zone::Battlefield);
    let three = g.give(g.them, THREE.name, Zone::Battlefield);
    assert!(blockable(&mut g, humble, two));
    assert!(!blockable(&mut g, humble, three));
}

/// The X of a spell is part of its mana value (CR 202.3e), so an X that leaves the spell no legal
/// target can't be announced.
#[test]
fn an_x_that_gives_the_spell_the_mana_value_has_no_target() {
    let mut g = game();
    let humble = g.give(g.them, HUMBLE.name, Zone::Battlefield);
    for _ in 0..5 {
        g.give(g.me, LAND.name, Zone::Battlefield);
    }
    let blaze = g.give(g.me, BLAZE.name, Zone::Hand);
    refresh(&mut g);
    g.pick(cast(blaze));
    let d = g.current();
    assert_eq!(d.kind, DecisionKind::X);
    assert_eq!(d.len(), 3, "X is 0, 1 or 2");
    g.choose(Choice(2));
    choose_target(&mut g, humble);
    g.pass_both();
    assert_eq!(g.s.object(humble).damage(), 2);
}

/// A spell that has left the stack is a source of damage as it last was there (see CR 608.2h),
/// so its mana value still counts the X announced for it. Its card in the graveyard has an X of 0.
#[test]
fn a_departed_spell_keeps_the_mana_value_of_its_x() {
    for (x, damage) in [(2, 1), (3, 0)] {
        let mut g = game();
        let humble = g.give(g.me, HUMBLE.name, Zone::Battlefield);
        let plain = g.give(g.me, PLAIN.name, Zone::Battlefield);
        for _ in 0..4 {
            g.give(g.me, LAND.name, Zone::Battlefield);
        }
        let spell = g.give(g.me, FORERUNNER.name, Zone::Hand);
        let counter = g.give(g.them, COUNTER.name, Zone::Hand);
        refresh(&mut g);
        g.pick(cast(spell));
        assert_eq!(g.current().kind, DecisionKind::X);
        g.choose(Choice(x));
        choose_target(&mut g, spell);
        assert_eq!(g.s.stack().len(), 2, "the spell and its trigger");
        g.choose(Choice(0));
        g.pick(cast(counter));
        choose_target(&mut g, spell);
        g.pass_both();
        assert_eq!(g.s.object(spell).zone(), Zone::Graveyard, "countered");
        assert_eq!(g.s.stack().len(), 1, "the trigger waits");
        g.pass_both();
        assert_eq!(g.s.object(plain).damage(), 1);
        assert_eq!(g.s.object(humble).damage(), damage, "X is {x}");
    }
}

/// A resolving spell still counts its X (see CR 202.3e).
#[test]
fn a_resolving_spell_keeps_the_mana_value_of_its_x() {
    for (x, damage) in [(2, 1), (3, 0)] {
        let mut g = game();
        let humble = g.give(g.me, HUMBLE.name, Zone::Battlefield);
        for _ in 0..4 {
            g.give(g.me, LAND.name, Zone::Battlefield);
        }
        let spell = g.give(g.me, STORM.name, Zone::Hand);
        refresh(&mut g);
        g.pick(cast(spell));
        assert_eq!(g.current().kind, DecisionKind::X);
        g.choose(Choice(x));
        choose_target(&mut g, spell);
        g.pass_both();
        assert_eq!(g.s.object(humble).damage(), damage, "X is {x}");
    }
}

/// Zero is even, so protection from odd mana values lets a spell with {X} for its cost target the
/// creature with every second X, and the values between them can't be announced.
#[test]
fn protection_from_odd_mana_values_leaves_every_second_x() {
    let mut g = game();
    let even = g.give(g.me, EVEN_HANDED.name, Zone::Battlefield);
    let two = g.give(g.them, TWO.name, Zone::Battlefield);
    let three = g.give(g.them, THREE.name, Zone::Battlefield);
    assert!(blockable(&mut g, even, two));
    assert!(!blockable(&mut g, even, three));

    let mut g = game();
    let even = g.give(g.them, EVEN_HANDED.name, Zone::Battlefield);
    for _ in 0..5 {
        g.give(g.me, LAND.name, Zone::Battlefield);
    }
    let blaze = g.give(g.me, BLAZE.name, Zone::Hand);
    refresh(&mut g);
    g.pick(cast(blaze));
    let d = g.current();
    assert_eq!(d.kind, DecisionKind::X);
    assert_eq!(d.len(), 3, "X is 0, 2 or 4");
    g.choose(Choice(2));
    choose_target(&mut g, even);
    g.pass_both();
    assert_eq!(g.s.object(even).damage(), 4);
}

/// The colors are those of the permanents as they are now.
#[test]
fn protection_from_each_color_among_your_permanents_follows_them() {
    let mut g = game();
    let shrine = g.give(g.me, SHRINE.name, Zone::Battlefield);
    let white = g.give(g.them, WHITE.name, Zone::Battlefield);
    assert!(blockable(&mut g, shrine, white), "none is colored yet");
    g.give(g.me, WHITE.name, Zone::Battlefield);
    assert!(!blockable(&mut g, shrine, white));
}

/// "This effect doesn't remove this Aura" (CR 702.16n) keeps the white Aura that gives protection
/// from white, and another white Aura is removed by it.
#[test]
fn an_aura_that_its_effect_doesnt_remove_stays() {
    let mut g = game();
    let plain = g.give(g.me, PLAIN.name, Zone::Battlefield);
    let white = g.give(g.them, WHITE.name, Zone::Battlefield);
    let first = g.give(g.me, WARD.name, Zone::Hand);
    g.pick(cast(first));
    choose_target(&mut g, plain);
    g.pass_both();
    g.current();
    assert_eq!(g.s.object(first).attached_to(), Some(plain));
    assert!(!blockable(&mut g, plain, white));
    let second = g.give(g.me, WARD.name, Zone::Battlefield);
    refresh(&mut g);
    assert!(!attach::may_enchant(&g.s, &g.t, second, plain));
}
