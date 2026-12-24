//! Tests for `Added::ChosenColor`, `Added::AnyColor(n)` and `TriggerEvent::TappedForMana`
//! (CR 106.12a, CR 605.1b, CR 605.4a, CR 605.5a).

use vellum_card::effect::build::{
    add_mana_of_kind, deal_damage_to, permanents, target, that_player, you,
};
use vellum_card::{
    Added, Amount, BasicLandTypes, ChosenKind, Cost, CostPart, Effect, Filter, LayerSpec,
    ManaChange, Modification, Replacement, Subject, Tapped, TargetSpec, Trigger,
};

use super::cast::Game;
use super::events::resolve_all;
use crate::facade::card::{
    Ability, CardDef, Face, ManaColor, ManaCost, ManaSet, Players, Subtype, Subtypes, Supertypes,
    Types,
};
use crate::facade::ids::Slot;
use crate::facade::state::Zone;
use crate::facade::{CardTable, Choice, Decision, Decklist, Opt, Profile};
use vellum_kernel::mana_memory::Keeps;

static BASIC_FOREST: CardDef = vellum_card::definition::card(
    "Test Forest",
    &[Face::EMPTY
        .supertypes(Supertypes::BASIC)
        .types(Types::LAND)
        .subtypes(Subtypes::of(&[Subtype::Forest]))],
);

static NONBASIC_LAND: CardDef = vellum_card::definition::card(
    "Test Nonbasic Land",
    &[Face::EMPTY
        .types(Types::LAND)
        .abilities(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))])],
);

static ELF: CardDef = vellum_card::definition::card(
    "Test Elf",
    &[Face {
        types: Types::CREATURE,
        power: Some(1),
        toughness: Some(1),
        abilities: &[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))],
        ..Face::EMPTY
    }],
);

static CHOSEN_AURA_CHANGE: ManaChange = ManaChange::Adds {
    tapped: Tapped::AttachedTo,
    added: Added::ChosenColor,
    produced: None,
};

static UTOPIA_AURA: CardDef = vellum_card::definition::card(
    "Test Utopia Aura",
    &[Face::EMPTY
        .cost(ManaCost::new(0, [0, 0, 0, 0, 1, 0]))
        .types(Types::ENCHANTMENT)
        .subtypes(Subtypes::of(&[Subtype::Aura]))
        .abilities(&[
            Ability::spell().target(&TargetSpec::permanent(Filter::Subtype(Subtype::Forest))),
            Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Color)),
            Ability::mana_change(&CHOSEN_AURA_CHANGE),
        ])],
);

static FERTILE_CHANGE: ManaChange = ManaChange::Adds {
    tapped: Tapped::AttachedTo,
    added: Added::AnyColor(1),
    produced: None,
};

static FERTILE_AURA: CardDef = vellum_card::definition::card(
    "Test Fertile Aura",
    &[Face::EMPTY
        .cost(ManaCost::new(1, [0, 0, 0, 0, 1, 0]))
        .types(Types::ENCHANTMENT)
        .subtypes(Subtypes::of(&[Subtype::Aura]))
        .abilities(&[
            Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
            Ability::mana_change(&FERTILE_CHANGE),
        ])],
);

static MARKET_CHANGE: ManaChange = ManaChange::Adds {
    tapped: Tapped::AttachedTo,
    added: Added::AnyColor(2),
    produced: None,
};

static MARKET_AURA: CardDef = vellum_card::definition::card(
    "Test Market Aura",
    &[Face::EMPTY
        .cost(ManaCost::new(3, [0, 0, 0, 0, 1, 0]))
        .types(Types::ENCHANTMENT)
        .subtypes(Subtypes::of(&[Subtype::Aura]))
        .abilities(&[
            Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
            Ability::mana_change(&MARKET_CHANGE),
        ])],
);

static GU_SPELL: CardDef = vellum_card::definition::card(
    "Test GU Spell",
    &[Face::EMPTY
        .cost(ManaCost::new(0, [0, 1, 0, 0, 1, 0]))
        .types(Types::SORCERY)
        .abilities(&[Ability::spell()])],
);

static GWU_SPELL: CardDef = vellum_card::definition::card(
    "Test GWU Spell",
    &[Face::EMPTY
        .cost(ManaCost::new(0, [1, 1, 0, 0, 1, 0]))
        .types(Types::SORCERY)
        .abilities(&[Ability::spell()])],
);

static TWO_G_SPELL: CardDef = vellum_card::definition::card(
    "Test 2G Spell",
    &[Face::EMPTY
        .cost(ManaCost::new(2, [0, 0, 0, 0, 1, 0]))
        .types(Types::SORCERY)
        .abilities(&[Ability::spell()])],
);

static BARBS: CardDef = vellum_card::definition::card(
    "Test Barbs",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::triggered(&Trigger::tapped_for_mana(
            Subject::A(Filter::Types(Types::LAND)),
            Players::EachPlayer,
        ))
        .effect(&deal_damage_to(that_player(), 1))])],
);

static BURNING: CardDef = vellum_card::definition::card(
    "Test Burning",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::triggered(&Trigger::tapped_for_mana(
            Subject::A(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Not(&Filter::Supertypes(Supertypes::BASIC)),
            ])),
            Players::EachPlayer,
        ))
        .effect(&deal_damage_to(that_player(), 1))])],
);

static CREATURE_TAP_PINGER: CardDef = vellum_card::definition::card(
    "Test Creature Mana Trigger",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::triggered(&Trigger::tapped_for_mana(
            Subject::A(Filter::Types(Types::CREATURE)),
            Players::You,
        ))
        .effect(&deal_damage_to(Players::EachOpponent, 1))])],
);

static TAP_SPELL: CardDef = vellum_card::definition::card(
    "Test Tap Spell",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::SORCERY)
        .abilities(&[Ability::spell()
            .target(&TargetSpec::permanent(Filter::Types(Types::LAND)))
            .effect(&Effect::Tap(target()))])],
);

static DARK_RITUAL_LIKE: CardDef = vellum_card::definition::card(
    "Test Ritual",
    &[Face::EMPTY
        .cost(ManaCost::NONE)
        .types(Types::INSTANT)
        .abilities(&[Ability::spell().effect(&add_mana_of_kind(
            you(),
            ManaColor::Black,
            Amount::Fixed(3),
        ))])],
);

static SAC_MANA_LAND: CardDef = vellum_card::definition::card(
    "Test Sac Mana Land",
    &[Face::EMPTY.types(Types::LAND).abilities(&[Ability::mana(
        Cost::of(ManaCost::NONE, &[CostPart::SACRIFICE]),
        ManaSet::one(ManaColor::Green),
    )])],
);

static TURN_INTO_MOUNTAIN: LayerSpec = LayerSpec {
    affected: permanents(Filter::Types(Types::LAND)),
    condition: None,
    modifications: &[Modification::SetLandTypes(BasicLandTypes::MOUNTAIN)],
};

static MOON: CardDef = vellum_card::definition::card(
    "Test Moon",
    &[Face::EMPTY
        .types(Types::ENCHANTMENT)
        .abilities(&[Ability::static_ability(&TURN_INTO_MOUNTAIN)])],
);

static CARDS: CardTable = CardTable::new(&[
    &BASIC_FOREST,
    &NONBASIC_LAND,
    &ELF,
    &UTOPIA_AURA,
    &FERTILE_AURA,
    &MARKET_AURA,
    &GU_SPELL,
    &GWU_SPELL,
    &TWO_G_SPELL,
    &BARBS,
    &BURNING,
    &CREATURE_TAP_PINGER,
    &TAP_SPELL,
    &DARK_RITUAL_LIKE,
    &SAC_MANA_LAND,
    &MOON,
]);

const DECK: &Decklist = &[
    (12, BASIC_FOREST.name),
    (4, NONBASIC_LAND.name),
    (4, ELF.name),
    (4, UTOPIA_AURA.name),
    (4, FERTILE_AURA.name),
    (4, MARKET_AURA.name),
    (4, GU_SPELL.name),
    (4, GWU_SPELL.name),
    (4, TWO_G_SPELL.name),
    (2, BARBS.name),
    (2, BURNING.name),
    (2, CREATURE_TAP_PINGER.name),
    (2, TAP_SPELL.name),
    (2, DARK_RITUAL_LIKE.name),
    (2, SAC_MANA_LAND.name),
    (2, MOON.name),
];

fn game() -> Game {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    g.s.set_profile(Profile {
        taps_mana: crate::facade::PlayerSet::only(me),
        ..Profile::EXACT
    });
    g
}

fn refresh(g: &mut Game) {
    crate::facade::continuous::layers::refresh(&mut g.s, &g.t, &mut g.x.events).unwrap();
}

fn mana(g: &Game, seat: crate::facade::ids::Seat, color: ManaColor) -> u8 {
    g.s.player(seat).mana().amounts()[color.index()]
}

fn find_opt(d: &Decision, pred: impl Fn(Opt) -> bool) -> Choice {
    (0..d.len() as u16)
        .map(Choice)
        .find(|&c| d.candidates.option(c).is_some_and(&pred))
        .expect("expected option to be offered")
}

fn cast_hand_card(g: &mut Game, card: Slot) {
    let d = g.decide();
    let c = find_opt(&d, |o| matches!(o, Opt::Cast { slot, .. } if slot == card));
    g.choose(c);
}

fn tap_for_mana(g: &mut Game, permanent: Slot) {
    let d = g.decide();
    let c = find_opt(
        &d,
        |o| matches!(o, Opt::Mana { slot, .. } if slot == permanent),
    );
    g.choose(c);
}

#[test]
fn utopia_sprawl_chosen_color_by_hand_and_in_payment() {
    let mut g = game();
    let forest = g.give(g.me, BASIC_FOREST.name, Zone::Battlefield);
    let forest2 = g.give(g.me, BASIC_FOREST.name, Zone::Battlefield);
    let aura = g.give(g.me, UTOPIA_AURA.name, Zone::Hand);
    let spell = g.give(g.me, GU_SPELL.name, Zone::Hand);
    refresh(&mut g);

    // Cast Utopia Aura targeting one of the Forests (identical Forests collapse to one target,
    // so the engine auto-targets and advances straight to the as-enters color choice).
    cast_hand_card(&mut g, aura);
    let d = g.decide();
    assert_eq!(d.len(), 5);
    g.choose(Choice(1)); // Blue
    let target_forest =
        g.s.object(aura)
            .attached_to()
            .expect("Utopia Aura attached to a Forest");
    let other_forest = if target_forest == forest {
        forest2
    } else {
        forest
    };

    // Untap both forests and tap the enchanted forest by hand -> pool gets {G}{U}.
    g.s.board().set_tapped(target_forest, false);
    g.s.board().set_tapped(other_forest, false);
    refresh(&mut g);
    tap_for_mana(&mut g, target_forest);
    assert_eq!(mana(&g, g.me, ManaColor::Green), 1);
    assert_eq!(mana(&g, g.me, ManaColor::Blue), 1);

    // Untap forest and empty pool, then cast GU_SPELL using only the enchanted forest.
    // Give a 0-mana instant so the turn does not auto-pass after GU_SPELL resolves.
    g.s.board().set_tapped(target_forest, false);
    g.s.empty_mana_pools(Keeps::default());
    let _hold = g.give(g.me, DARK_RITUAL_LIKE.name, Zone::Hand);
    refresh(&mut g);
    cast_hand_card(&mut g, spell);
    resolve_all(&g.t, &mut g.s, &mut g.x);
    assert!(g.s.object(target_forest).is_tapped());
    assert!(!g.s.object(other_forest).is_tapped());
}

#[test]
fn fertile_ground_payment_solver_uses_extra_mana_as_any_color() {
    let mut g = game();
    let forest = g.give(g.me, BASIC_FOREST.name, Zone::Battlefield);
    let aura = g.give(g.me, FERTILE_AURA.name, Zone::Battlefield);
    g.s.board().attach(aura, forest);
    let spell = g.give(g.me, GU_SPELL.name, Zone::Hand);
    let _hold = g.give(g.me, DARK_RITUAL_LIKE.name, Zone::Hand);
    refresh(&mut g);

    // Cast GU spell with just the one enchanted Forest.
    cast_hand_card(&mut g, spell);
    resolve_all(&g.t, &mut g.s, &mut g.x);
    assert_eq!(g.s.object(spell).zone(), Zone::Graveyard);
    assert!(g.s.object(forest).is_tapped());
    assert_eq!(mana(&g, g.me, ManaColor::Green), 0);
    assert_eq!(mana(&g, g.me, ManaColor::Blue), 0);
}

#[test]
fn fertile_ground_by_hand_prompts_for_any_color() {
    let mut g = game();
    let forest = g.give(g.me, BASIC_FOREST.name, Zone::Battlefield);
    let aura = g.give(g.me, FERTILE_AURA.name, Zone::Battlefield);
    g.s.board().attach(aura, forest);
    refresh(&mut g);

    tap_for_mana(&mut g, forest);
    let d = g.decide();
    assert_eq!(d.len(), 5);
    // Red is index 3 in WUBRG.
    g.choose(Choice(3));
    assert_eq!(mana(&g, g.me, ManaColor::Green), 1);
    assert_eq!(mana(&g, g.me, ManaColor::Red), 1);
}

#[test]
fn market_festival_adds_two_of_different_colors() {
    let mut g = game();
    let forest = g.give(g.me, BASIC_FOREST.name, Zone::Battlefield);
    let aura = g.give(g.me, MARKET_AURA.name, Zone::Battlefield);
    g.s.board().attach(aura, forest);
    let spell = g.give(g.me, GWU_SPELL.name, Zone::Hand);
    let _hold = g.give(g.me, DARK_RITUAL_LIKE.name, Zone::Hand);
    refresh(&mut g);

    cast_hand_card(&mut g, spell);
    resolve_all(&g.t, &mut g.s, &mut g.x);
    assert_eq!(g.s.object(spell).zone(), Zone::Graveyard);
    assert!(g.s.object(forest).is_tapped());
}

#[test]
fn utopia_sprawl_falls_off_when_forest_loses_subtype() {
    let mut g = game();
    let forest = g.give(g.me, BASIC_FOREST.name, Zone::Battlefield);
    let aura = g.give(g.me, UTOPIA_AURA.name, Zone::Battlefield);
    g.s.board().attach(aura, forest);
    let _moon = g.give(g.me, MOON.name, Zone::Battlefield);
    refresh(&mut g);
    resolve_all(&g.t, &mut g.s, &mut g.x);
    assert_eq!(g.s.object(aura).zone(), Zone::Graveyard);
}

#[test]
fn manabarbs_tapping_three_lands_puts_three_triggers_above_spell() {
    let mut g = game();
    let _barbs = g.give(g.them, BARBS.name, Zone::Battlefield);
    let _f1 = g.give(g.me, BASIC_FOREST.name, Zone::Battlefield);
    let _f2 = g.give(g.me, BASIC_FOREST.name, Zone::Battlefield);
    let _f3 = g.give(g.me, BASIC_FOREST.name, Zone::Battlefield);
    let spell = g.give(g.me, TWO_G_SPELL.name, Zone::Hand);
    refresh(&mut g);

    cast_hand_card(&mut g, spell);
    // All three triggers should be on the stack above the spell (4 items total).
    assert_eq!(g.s.stack().len(), 4);
    resolve_all(&g.t, &mut g.s, &mut g.x);
    assert_eq!(g.s.player(g.me).life(), 17);
}

#[test]
fn tapped_by_effect_does_not_trigger() {
    let mut g = game();
    let _barbs = g.give(g.them, BARBS.name, Zone::Battlefield);
    let forest = g.give(g.me, BASIC_FOREST.name, Zone::Battlefield);
    let tap_spell = g.give(g.me, TAP_SPELL.name, Zone::Hand);
    let _hold = g.give(g.me, DARK_RITUAL_LIKE.name, Zone::Hand);
    refresh(&mut g);

    // Only one legal target (forest), so it is auto-targeted.
    cast_hand_card(&mut g, tap_spell);
    resolve_all(&g.t, &mut g.s, &mut g.x);
    assert!(g.s.object(forest).is_tapped());
    assert_eq!(g.s.player(g.me).life(), 20);
}

#[test]
fn burning_earth_ignores_basic_lands() {
    let mut g = game();
    let _burning = g.give(g.them, BURNING.name, Zone::Battlefield);
    let basic = g.give(g.me, BASIC_FOREST.name, Zone::Battlefield);
    let nonbasic = g.give(g.me, NONBASIC_LAND.name, Zone::Battlefield);
    refresh(&mut g);

    tap_for_mana(&mut g, basic);
    assert_eq!(g.s.stack().len(), 0);
    assert_eq!(g.s.player(g.me).life(), 20);

    tap_for_mana(&mut g, nonbasic);
    assert_eq!(g.s.stack().len(), 1);
    resolve_all(&g.t, &mut g.s, &mut g.x);
    assert_eq!(g.s.player(g.me).life(), 19);
}

#[test]
fn creature_tapped_for_mana_triggers_creature_form() {
    let mut g = game();
    let _pinger = g.give(g.me, CREATURE_TAP_PINGER.name, Zone::Battlefield);
    let elf = g.give(g.me, ELF.name, Zone::Battlefield);
    let _hold = g.give(g.me, DARK_RITUAL_LIKE.name, Zone::Hand);
    refresh(&mut g);

    let d = g.decide();
    let c = (0..d.len() as u16)
        .map(Choice)
        .find(|&c| matches!(d.candidates.option(c), Some(Opt::Mana { slot, .. }) if slot == elf))
        .unwrap_or_else(|| panic!("expected Opt::Mana for elf {elf:?}, got {d:?}"));
    g.choose(c);
    resolve_all(&g.t, &mut g.s, &mut g.x);
    assert_eq!(g.s.player(g.them).life(), 19);
}

#[test]
fn non_tap_mana_ability_does_not_trigger() {
    let mut g = game();
    let _barbs = g.give(g.them, BARBS.name, Zone::Battlefield);
    let sac_land = g.give(g.me, SAC_MANA_LAND.name, Zone::Battlefield);
    let ritual = g.give(g.me, DARK_RITUAL_LIKE.name, Zone::Hand);
    refresh(&mut g);

    // Sacrifice-only mana ability has no {T} in cost -> does not trigger Barbs.
    tap_for_mana(&mut g, sac_land);
    assert_eq!(g.s.stack().len(), 0);
    assert_eq!(g.s.player(g.me).life(), 20);

    // Dark Ritual-like spell adds mana without tapping a land -> does not trigger Barbs.
    cast_hand_card(&mut g, ritual);
    resolve_all(&g.t, &mut g.s, &mut g.x);
    assert_eq!(g.s.player(g.me).life(), 20);
}

#[test]
fn any_color_zero_is_malformed() {
    static BAD_CHANGE: ManaChange = ManaChange::Adds {
        tapped: Tapped::AttachedTo,
        added: Added::AnyColor(0),
        produced: None,
    };
    static BAD_CARD: CardDef = CardDef {
        name: "Bad AnyColor Zero",
        shape: vellum_card::definition::Shape::Single,
        faces: &[Face::EMPTY
            .types(Types::ENCHANTMENT)
            .abilities(&[Ability::mana_change(&BAD_CHANGE)])],
        tokens: &[],
    };
    assert!(BAD_CARD.check().is_err());
}
