//! Cards that no generated scenario could play, because the card table refused a rule the engine
//! reads, an opening asked for something the card itself takes away, or no starting position holds
//! what the card needs. Each fixture has the abilities of the real card it is named for, which may
//! have no file yet.

use vellum_card::prelude::*;
use vellum_card::{
    CardDef, Chosen, CostAction, DamageMatch, Face, Governed, Measure, Replaced, Replacement,
    Subtype, Subtypes, Supertypes, TargetKind, ZoneSet,
};
use vellum_card_shared::tokens::{CLUE, investigate};
use vellum_engine::{CardTable, DecisionKind, TurnStep};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::{CARDS, names, props};
use vellum_cards::derive;

const CREATURE: Filter = Filter::Types(Types::CREATURE);
const YOURS: Filter = Filter::Whose(&Players::You);

const fn face(name: &'static str, types: Types, cost: &str) -> Face {
    Face::EMPTY.named(name).types(types).cost(mana(cost))
}

const fn aura(name: &'static str, cost: &str) -> Face {
    face(name, Types::ENCHANTMENT, cost).subtypes(Subtypes::of(&[Subtype::Aura]))
}

/// "Enchanted creature attacks each combat if able."
static BLOODSHED_FEVER: CardDef = aura("Bloodshed Fever", "{R}")
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(Objects::AttachedTo),
            when: When::AsUsual,
        }),
    ])
    .card();

/// Prevents combat damage that would be dealt to the enchanted creature, and dealt by it.
static SANDSKIN: CardDef = aura("Sandskin", "{2}{W}")
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::replacing(&Replacement {
            replaces: Replaced::Damage(&DamageMatch {
                to: Some(Recipients::Permanents(Objects::AttachedTo)),
                combat: Some(true),
                ..DamageMatch::ANY
            }),
            rewrite: Rewrite::PreventAll,
        }),
        Ability::replacing(&Replacement {
            replaces: Replaced::Damage(&DamageMatch {
                source: Filter::OneOf(&Objects::AttachedTo),
                combat: Some(true),
                ..DamageMatch::ANY
            }),
            rewrite: Rewrite::PreventAll,
        }),
    ])
    .card();

const CREATURE_CARDS: Amount =
    Amount::Count(&cards_in(Zone::Graveyard, &Players::EachPlayer, CREATURE));

/// Counts the creature cards in each player's graveyard.
static LHURGOYF: CardDef = face("Lhurgoyf", Types::CREATURE, "{2}{G}{G}")
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(&CREATURE_CARDS, &Amount::Plus(1, &CREATURE_CARDS))],
    })])
    .card();

/// Taps X other Knights, where X also limits the power of the target.
static ARYEL: CardDef = face("Aryel, Knight of Windgrace", Types::CREATURE, "{2}{W}{B}")
    .supertypes(Supertypes::LEGENDARY)
    .subtypes(Subtypes::of(&[Subtype::Human, Subtype::Knight]))
    .power_toughness(4, 4)
    .abilities(&[Ability::activated(Cost::of(
        mana("{B}"),
        &[
            CostPart::TAP,
            CostPart::tap_x(Filter::All(&[Filter::Subtype(Subtype::Knight), YOURS])),
        ],
    ))
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::All(&[
            CREATURE,
            Filter::stat(Stat::Power, Comparison::AtMost, StatValue::X),
        ]),
    ))
    .effect(&destroy(target()))])
    .card();

/// Can be cast only once a creature was dealt damage.
static FATAL_BLOW: CardDef = face("Fatal Blow", Types::INSTANT, "{B}")
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[CREATURE, Filter::DealtDamageThisTurn]),
        ))
        .effect(&destroy_without_regeneration(target()))])
    .card();

/// Can be cast only beside two Vampires.
static FEAST_OF_BLOOD: CardDef = face("Feast of Blood", Types::SORCERY, "{1}{B}")
    .cast_only_if(&Condition::Compare(
        Amount::Count(&permanents(Filter::All(&[
            Filter::Subtype(Subtype::Vampire),
            YOURS,
            Filter::InZone(Zone::Battlefield),
        ]))),
        Comparison::AtLeast,
        Amount::Fixed(2),
    ))
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[destroy(target()), gain_life(you(), 4)]))])
    .card();

/// Asks for a target as the first spell of a prelude that player 0 casts goes on the stack.
static DEATHBRINGER_LIEGE: CardDef = face("Deathbringer Liege", Types::CREATURE, "{2}{W}{B}")
    .power_toughness(3, 4)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colors(Colors::WHITE)))
            .target(&TargetSpec::creature())
            .effect(&may(you(), &Effect::Tap(target()))),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colors(Colors::BLACK)))
            .target(&TargetSpec::creature())
            .effect(&may(you(), &destroy(target()))),
    ])
    .card();

/// The creature that is one too few for its second cost pays for its first.
static EATER_OF_HOPE: CardDef = face("Eater of Hope", Types::CREATURE, "{5}{B}{B}")
    .power_toughness(6, 4)
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{B}"),
            &[CostPart::sacrifice_another(CREATURE)],
        ))
        .effect(&regenerate(this())),
        Ability::activated(Cost::of(
            mana("{2}{B}"),
            &[CostPart::Chosen(
                CostAction::Sacrifice,
                Chosen {
                    zone: Zone::Battlefield,
                    filter: CREATURE,
                    other: true,
                    measure: Measure::Count(2),
                },
            )],
        ))
        .target(&TargetSpec::creature())
        .effect(&destroy(target())),
    ])
    .card();

/// Leaves its controller nothing to do, and so no priority, with two of its three Clues.
static TAMIYOS_JOURNAL: CardDef = face("Tamiyo's Journal", Types::ARTIFACT, "{5}")
    .supertypes(Supertypes::LEGENDARY)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&investigate()),
        Ability::activated(Cost::of_parts(&[
            CostPart::TAP,
            CostPart::sacrifice_n(Filter::Subtype(Subtype::Clue), 3),
        ]))
        .effect(&search(you(), Filter::Any, Found::ToHand)),
    ])
    .card()
    .creating(&[&CLUE]);

/// Discards the card that would keep its controller's priority after their last land.
static FLUBS: CardDef = face("Flubs, the Fool", Types::CREATURE, "{G}{U}{R}")
    .supertypes(Supertypes::LEGENDARY)
    .power_toughness(0, 5)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::ExtraLandPlays(1),
            when: When::AsUsual,
        }),
        Ability::triggered(&const { Trigger::plays_from(Players::You, ZoneSet::ALL) }).effect(
            &if_else(
                Condition::Compare(
                    Amount::Count(&hand_of(&Players::You)),
                    Comparison::Equal,
                    Amount::Fixed(0),
                ),
                &draw(you(), 1),
                &discard(you(), 1),
            ),
        ),
    ])
    .card();

static SKELETON: CardDef = Face::EMPTY
    .named("Skeleton Token")
    .types(Types::CREATURE)
    .subtypes(Subtypes::of(&[Subtype::Skeleton]))
    .colors(Colors::BLACK)
    .power_toughness(1, 1)
    .abilities(&[Ability::activated(Cost::mana(mana("{B}"))).effect(&regenerate(this()))])
    .card();

/// Destroys its own tokens as it leaves the battlefield.
static DRUDGE_SPELL: CardDef = face("Drudge Spell", Types::ENCHANTMENT, "{B}{B}")
    .abilities(&[
        Ability::activated(Cost::of(
            mana("{B}"),
            &[CostPart::exile(2, Zone::Graveyard, CREATURE)],
        ))
        .effect(&create_tokens(you(), &SKELETON, 1)),
        Ability::triggered(&Trigger::LEAVES).effect(&destroy_without_regeneration(permanents(
            Filter::All(&[Filter::Subtype(Subtype::Skeleton), Filter::Token]),
        ))),
    ])
    .card()
    .creating(&[&SKELETON]);

static FIXTURES: &[&CardDef] = &[
    &BLOODSHED_FEVER,
    &SANDSKIN,
    &LHURGOYF,
    &ARYEL,
    &FATAL_BLOW,
    &FEAST_OF_BLOOD,
    &DEATHBRINGER_LIEGE,
    &EATER_OF_HOPE,
    &TAMIYOS_JOURNAL,
    &FLUBS,
    &DRUDGE_SPELL,
];

fn cards() -> &'static CardTable {
    Box::leak(Box::new(CardTable::overriding(&CARDS, FIXTURES)))
}

#[test]
fn every_card_has_generated_scenarios_and_they_play() {
    let cards = cards();
    let mut wrong = Vec::new();
    for &def in FIXTURES {
        let generated = derive::for_card_with(cards, def);
        if generated.scenarios.is_empty() {
            wrong.push(format!("{}: no scenarios", def.name));
        }
        wrong.extend((generated.failures.iter()).map(|f| format!("{}: {f}", def.name)));
        for scenario in &generated.scenarios {
            if let Err(failure) = vellum_scenario::run(cards, scenario) {
                wrong.push(format!("{}: {}: {failure:?}", def.name, scenario.name));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

const MAIN: Scenario = Scenario::new("").at(1, P0, TurnStep::PrecombatMain);
const BEARS: &str = props::GREEN_CREATURE.card;
const KNIGHT: &str = names::BLACK_KNIGHT;

const FEVER: &str = "Bloodshed Fever";
const SKIN: &str = "Sandskin";
const GOYF: &str = "Lhurgoyf";
const LEADER: &str = "Aryel, Knight of Windgrace";

const RULES: &[Scenario] = &[
    MAIN.titled(
        "Finishing the declaration without the creature with Bloodshed Fever isn't offered",
    )
    .battlefield(P0, &[names::MOUNTAIN, BEARS, props::FLIER.card])
    .hand(P0, &[FEVER])
    .actions(&[
        ME.casts(FEVER),
        ME.targets(BEARS),
        Resolve,
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.deciding(DecisionKind::Attacker, 2),
        ME.attacks_with(BEARS),
        ME.done_attacking(),
        advance_to(1, TurnStep::PostcombatMain),
        THEM.life(18),
    ]),
    MAIN.titled("Sandskin prevents the combat damage dealt by its creature and none from a spell")
        .battlefield(
            P0,
            &[
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::MOUNTAIN,
                BEARS,
            ],
        )
        .hand(P0, &[SKIN, names::LIGHTNING_BOLT])
        .actions(&[
            ME.casts(SKIN),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(20),
            ME.casts(names::LIGHTNING_BOLT),
            ME.targets(BEARS),
            Resolve,
            ME.controls(BEARS, 0),
        ]),
    MAIN.titled("Sandskin's creature and the one that blocks it both survive combat")
        .battlefield(P0, &[names::PLAINS, names::PLAINS, names::PLAINS, BEARS])
        .battlefield(P1, &[props::GREEN_WHITE_CREATURE.card])
        .hand(P0, &[SKIN])
        .actions(&[
            ME.casts(SKIN),
            ME.targets(BEARS),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            THEM.chooses(DecisionKind::Blocker, props::GREEN_WHITE_CREATURE.card),
            advance_to(1, TurnStep::PostcombatMain),
            ME.controls(BEARS, 1),
            THEM.controls(props::GREEN_WHITE_CREATURE.card, 1),
        ]),
    MAIN.titled("Lhurgoyf counts the creature cards in both graveyards")
        .battlefield(P0, &[GOYF])
        .graveyard(P0, &[BEARS, props::INSTANT.card])
        .graveyard(P1, &[props::FLIER.card])
        .actions(&[ME.pt(GOYF, 2, 3)]),
    MAIN.titled(
        "Aryel can't tap fewer Knights than the power of every creature there is to destroy",
    )
    .battlefield(P0, &[LEADER, KNIGHT, KNIGHT, names::SWAMP])
    .battlefield(P1, &[props::VANILLA.card])
    .actions(&[
        ME.activates(LEADER, 0),
        ME.targets(props::VANILLA.card),
        Resolve,
        ME.tapped(KNIGHT, 2),
        THEM.controls(props::VANILLA.card, 0),
    ]),
    MAIN.titled(
        "Aryel can't be activated with one Knight to tap and no creature of power 1 or less",
    )
    .battlefield(P0, &[LEADER, KNIGHT, names::SWAMP])
    .battlefield(P1, &[props::VANILLA.card])
    // A spell to cast, so that player 0 is given priority.
    .hand(P0, &[props::COLORLESS_CREATURE.card])
    .actions(&[ME.can_activate(LEADER, false)]),
];

#[test]
fn the_rules_these_cards_need_are_applied() {
    let cards = cards();
    let wrong: Vec<String> = (RULES.iter())
        .filter_map(|scenario| {
            let failure = vellum_scenario::run(cards, scenario).err()?;
            Some(format!("{}: {failure:?}", scenario.name))
        })
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
