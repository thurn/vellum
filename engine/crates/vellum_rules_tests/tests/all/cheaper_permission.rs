//! A card that two effects let its player cast, one of which has the spell cost more. The player
//! chooses which one they use (see CR 601.3), so the cast pays no increase that another permission
//! does not ask for.

use vellum_card::definition::Shape;
use vellum_card::effect::build::{change_rule, gain_life, permit_cast, target, you};
use vellum_card::prelude::*;
use vellum_card::{FlashbackCost, Modification};

use super::LAND;
use super::cast::{Game, cast, index_of};
use crate::facade::ids::Slot;
use crate::facade::{CardTable, Decklist, Opt, Profile};

static YOUR_CARD: TargetSpec = TargetSpec::graveyard_card(yours());

/// "{0}: You may cast target card from your graveyard this turn. It costs {2} more to cast this way.
/// If that spell would be put into your graveyard, exile it instead." and "{0}: You may cast target
/// card from your graveyard this turn."
static ADVOCATE: CardDef = card(
    "Test Advocate",
    &[Face::EMPTY.types(Types::ARTIFACT).abilities(&[
        Ability::activated(Cost::NONE)
            .target(&YOUR_CARD)
            .effect(&permit_cast(
                you(),
                target(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.costing_more(2).exiled_instead(),
            )),
        Ability::activated(Cost::NONE)
            .target(&YOUR_CARD)
            .effect(&permit_cast(
                you(),
                target(),
                Duration::EndOfTurn,
                CastTerms::PLAIN,
            )),
    ])],
);

/// A rule change that lets its player cast `spells` from their graveyard for `parts` more.
const fn from_graveyard(spells: Filter, parts: &'static [CostPart]) -> RuleChange {
    RuleChange {
        players: Players::You,
        what: Governed::CastFromGraveyard {
            spells,
            parts,
            enters_with: None,
        },
        when: When::AsUsual,
    }
}

/// "{0}: You may cast instant and sorcery spells from your graveyard this turn."
static WILL: CardDef = card(
    "Test Will",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::activated(Cost::NONE).effect(&change_rule(
            &from_graveyard(instant_or_sorcery(), &[]),
            Duration::EndOfTurn,
        ))])],
);

/// "You may cast spells from your graveyard by paying 3 life in addition to paying their other
/// costs."
static LIFE: CardDef = card(
    "Test Life Will",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::rule_change(&from_graveyard(
            Filter::Any,
            &[CostPart::pay_life(3)],
        ))])],
);

/// "You may cast spells with mana value 3 or less from your graveyard."
static SMALL: CardDef = card(
    "Test Small Will",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::rule_change(&from_graveyard(
            mana_value_at_most(3),
            &[],
        ))])],
);

/// "Once during each of your turns, you may cast a sorcery spell from your graveyard."
static ONCE: CardDef = card(
    "Test Once",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::cast_from_graveyard_each_turn(&Filter::Types(
            Types::SORCERY,
        ))])],
);

/// "Each sorcery card in your graveyard has flashback. The flashback cost is equal to its mana
/// cost."
static GRANTER: CardDef = card(
    "Test Granter",
    &[Face::EMPTY
        .types(Types::ARTIFACT)
        .abilities(&[Ability::static_ability(&LayerSpec {
            affected: Objects::Everywhere(Filter::All(&[
                Filter::Owned(&Players::You),
                Filter::InZone(Zone::Graveyard),
                Filter::Types(Types::SORCERY),
            ])),
            condition: None,
            modifications: &[Modification::GrantFlashback {
                cost: FlashbackCost::ItsManaCost,
            }],
        })])],
);

/// A {1} sorcery: "You gain 1 life."
static PRAYER: CardDef = card(
    "Test Prayer",
    &[Face::EMPTY
        .cost(mana("{1}"))
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&gain_life(you(), 1))])],
);

/// A {X}{1} sorcery: "You gain X life."
static GROW: CardDef = card(
    "Test Growing Prayer",
    &[Face::EMPTY
        .cost(mana("{X}{1}"))
        .types(Types::SORCERY)
        .abilities(&[Ability::spell().effect(&Effect::GainLife {
            player: Players::You,
            amount: Amount::X,
        })])],
);

/// A {1} creature with a {1} sorcery Adventure.
static ERRANT: CardDef = card_with_shape(
    "Test Praying Errant",
    Shape::Adventure,
    &[
        Face::EMPTY
            .cost(mana("{1}"))
            .types(Types::CREATURE)
            .power_toughness(1, 1)
            .for_shape(Shape::Adventure, FaceIx::FRONT),
        Face::EMPTY
            .named("Test Praying Errand")
            .cost(mana("{1}"))
            .types(Types::SORCERY)
            .abilities(&[Ability::spell().effect(&gain_life(you(), 1))])
            .for_shape(Shape::Adventure, FaceIx::BACK),
    ],
);

static CARDS: CardTable = CardTable::new(&[
    &LAND, &ADVOCATE, &WILL, &LIFE, &SMALL, &ONCE, &GRANTER, &PRAYER, &GROW, &ERRANT,
]);
const DECK: &Decklist = &[
    (20, LAND.name),
    (1, ADVOCATE.name),
    (1, WILL.name),
    (1, LIFE.name),
    (1, SMALL.name),
    (1, ONCE.name),
    (1, GRANTER.name),
    (2, PRAYER.name),
    (2, GROW.name),
    (2, ERRANT.name),
];

/// The abilities of [`ADVOCATE`]: the permission for {2} more, and the one for the card's own costs.
const FOR_MORE: u8 = 0;
const AS_IS: u8 = 1;

/// A game in which `player` has `lands` lands, the permanents `others`, an [`ADVOCATE`] and the card
/// `spell` in their graveyard. Returns the game, the advocate and the card.
fn game(lands: usize, others: &[&CardDef], spell: &CardDef) -> (Game, Slot, Slot) {
    let mut g = Game::with(&CARDS, DECK, Profile::EXACT);
    let me = g.me;
    for _ in 0..lands {
        g.give(me, LAND.name, Zone::Battlefield);
    }
    for other in others {
        g.give(me, other.name, Zone::Battlefield);
    }
    let advocate = g.give(me, ADVOCATE.name, Zone::Battlefield);
    let spell = g.give(me, spell.name, Zone::Graveyard);
    (g, advocate, spell)
}

/// Activates the ability at `index` of `source` and resolves it, with the only target there is.
fn activate(g: &mut Game, source: Slot, index: u8) {
    g.pick(Opt::Activate {
        slot: source,
        ability: vellum_card::ObjectAbility::Own(vellum_card::AbilityIx::new(index)),
    });
    g.pass_both();
}

fn offered(g: &mut Game, opt: Opt) -> bool {
    index_of(&g.current(), opt).is_some()
}

fn tapped(g: &Game) -> usize {
    (g.s.battlefield().iter())
        .filter(|&&slot| g.s.object(slot).is_tapped())
        .count()
}

/// Casts [`PRAYER`] with one land, where only a cast without the increase can be paid for, and
/// returns the zone it goes to as it resolves.
fn cast_for_one(mut g: Game, prayer: Slot) -> Zone {
    g.pick(cast(prayer));
    assert_eq!(tapped(&g), 1);
    g.pass_both();
    g.s.object(prayer).zone()
}

#[test]
fn a_permission_alone_has_the_spell_cost_more() {
    let (mut g, advocate, prayer) = game(1, &[], &PRAYER);
    activate(&mut g, advocate, FOR_MORE);
    assert!(!offered(&mut g, cast(prayer)));

    let (mut g, advocate, prayer) = game(4, &[], &PRAYER);
    activate(&mut g, advocate, FOR_MORE);
    g.pick(cast(prayer));
    assert_eq!(tapped(&g), 3);
    g.pass_both();
    assert_eq!(g.s.object(prayer).zone(), Zone::Exile);
}

#[test]
fn another_permission_on_the_card_is_used_in_either_order() {
    for order in [[FOR_MORE, AS_IS], [AS_IS, FOR_MORE]] {
        let (mut g, advocate, prayer) = game(1, &[], &PRAYER);
        for index in order {
            activate(&mut g, advocate, index);
        }
        assert_eq!(cast_for_one(g, prayer), Zone::Graveyard, "{order:?}");
    }
}

#[test]
fn a_rule_change_for_the_graveyard_is_used_in_either_order() {
    for will_first in [false, true] {
        let (mut g, advocate, prayer) = game(1, &[], &PRAYER);
        let will = g.give(g.me, WILL.name, Zone::Battlefield);
        if will_first {
            activate(&mut g, will, 0);
        }
        activate(&mut g, advocate, FOR_MORE);
        if !will_first {
            activate(&mut g, will, 0);
        }
        assert_eq!(cast_for_one(g, prayer), Zone::Graveyard);
    }
}

#[test]
fn a_permanent_s_permission_for_each_turn_is_used() {
    let (mut g, advocate, prayer) = game(1, &[&ONCE], &PRAYER);
    activate(&mut g, advocate, FOR_MORE);
    assert_eq!(cast_for_one(g, prayer), Zone::Graveyard);
}

#[test]
fn a_flashback_that_a_static_ability_gives_is_used() {
    let (mut g, advocate, prayer) = game(1, &[&GRANTER], &PRAYER);
    activate(&mut g, advocate, FOR_MORE);
    assert_eq!(cast_for_one(g, prayer), Zone::Exile);
}

/// The rule change lets the Adventure be cast and not the creature, which only the permission for
/// {2} more allows.
#[test]
fn each_face_is_cast_under_what_allows_it_for_less() {
    for (lands, creature_offered) in [(1, false), (3, true)] {
        let (mut g, advocate, errant) = game(lands, &[], &ERRANT);
        let will = g.give(g.me, WILL.name, Zone::Battlefield);
        activate(&mut g, advocate, FOR_MORE);
        activate(&mut g, will, 0);
        let adventure = Opt::cast(errant, FaceIx::BACK, Castings::NONE);
        assert_eq!(offered(&mut g, cast(errant)), creature_offered);
        assert!(offered(&mut g, adventure));
        if creature_offered {
            g.pick(cast(errant));
            assert_eq!(tapped(&g), 3);
        } else {
            g.pick(adventure);
            assert_eq!(tapped(&g), 1);
        }
    }
}

/// A rule change that asks for life is no better than the increase, so the permission stays in use.
#[test]
fn a_rule_change_that_asks_for_life_is_not_used_instead() {
    let (mut g, advocate, prayer) = game(3, &[&LIFE], &PRAYER);
    activate(&mut g, advocate, FOR_MORE);
    let life = g.s.player(g.me).life();
    g.pick(cast(prayer));
    assert_eq!(tapped(&g), 3);
    assert_eq!(g.s.player(g.me).life(), life);
}

/// A rule change for spells with a small mana value would stop the caster from announcing a large
/// X, which the permission for {2} more allows.
#[test]
fn a_rule_change_that_limits_x_is_not_used_instead() {
    let (mut g, advocate, grow) = game(8, &[&SMALL], &GROW);
    activate(&mut g, advocate, FOR_MORE);
    g.pick(cast(grow));
    let d = g.decide();
    assert_eq!(d.len(), 6, "X from 0 to 5: {d:?}");
}
