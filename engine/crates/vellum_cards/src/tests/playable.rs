//! Cards whose generated scenarios once stopped at a position the generator had built wrongly:
//! a choice between objects of one name, or an assertion the position made false. Each fixture
//! has the abilities of the real card it is named for, which may have no file yet.

use vellum_card::prelude::*;
use vellum_card::{CardDef, Face, Subject, Subtype, Subtypes, TargetKind, TriggerEvent};
use vellum_card_shared::tokens::{FOOD, POWERSTONE};
use vellum_engine::CardTable;

use crate::{CARDS, derive};

const ARTIFACT: Filter = Filter::Types(Types::ARTIFACT);
const LAND: Filter = Filter::Types(Types::LAND);
const YOURS: Filter = Filter::Whose(&Players::You);
const YOUR_CREATURE: Filter = Filter::All(&[Filter::Types(Types::CREATURE), YOURS]);

const fn artifact(name: &'static str, generic: u8) -> Face {
    Face::EMPTY
        .named(name)
        .types(Types::ARTIFACT)
        .cost(ManaCost::generic(generic))
}

const fn creature(name: &'static str, cost: &str, power: i8, toughness: i8) -> Face {
    Face::EMPTY
        .named(name)
        .types(Types::CREATURE)
        .cost(mana(cost))
        .power_toughness(power, toughness)
}

/// An anthem that finds its creatures by a keyword.
static FAVORABLE_WINDS: CardDef = Face::EMPTY
    .named("Favorable Winds")
    .types(Types::ENCHANTMENT)
    .cost(mana("{1}{U}"))
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            YOURS,
            Filter::Keywords(Keywords::FLYING),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 1)],
    })])
    .card();

/// Three Food tokens: tapping one leaves two whose ability can be activated.
static BAG_END_BANQUET: CardDef = artifact("Bag End Banquet", 6)
    .abilities(&[when_enters(&create_tokens(you(), &FOOD, 3))])
    .card()
    .creating(&[&FOOD]);

/// A trigger on each attacker a filter accepts.
static UTVARA_HELLKITE: CardDef = creature("Utvara Hellkite", "{6}{R}{R}", 6, 6)
    .subtypes(Subtypes::of(&[Subtype::Dragon]))
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::Attacks,
        Subject::A(Filter::All(&[Filter::Subtype(Subtype::Dragon), YOURS])),
    ))
    .effect(&draw(you(), 1))])
    .card();

/// Untaps an artifact, where each player had one of the same name.
static MANIFOLD_KEY: CardDef = artifact("Manifold Key", 1)
    .abilities(
        &[Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(TargetKind::Permanent, ARTIFACT).other())
            .effect(&Effect::Untap(target()))],
    )
    .card();

/// Sacrifices artifacts to destroy one, where each player had one of the same name.
static KRARK_CLAN_ENGINEERS: CardDef = creature("Krark-Clan Engineers", "{3}{R}", 2, 2)
    .abilities(&[
        Ability::activated(Cost::of(mana("{R}"), &[CostPart::sacrifice_n(ARTIFACT, 2)]))
            .target(&TargetSpec::one(TargetKind::Permanent, ARTIFACT))
            .effect(&destroy(target())),
    ])
    .card();

/// Can be one of the three artifacts it sacrifices.
static KULDOTHA_FORGEMASTER: CardDef = Face::EMPTY
    .named("Kuldotha Forgemaster")
    .types(Types::ARTIFACT.union(Types::CREATURE))
    .cost(ManaCost::generic(5))
    .power_toughness(3, 5)
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::sacrifice_n(ARTIFACT, 3),
    ]))
    .effect(&draw(you(), 1))])
    .card();

/// Sacrifices a Swamp after a Swamp paid its mana.
static MIRE_SHADE: CardDef = creature("Mire Shade", "{B}{B}", 1, 1)
    .abilities(&[Ability::activated(Cost::of(
        mana("{B}"),
        &[CostPart::sacrifice(Filter::Subtype(Subtype::Swamp))],
    ))
    .as_a_sorcery()
    .effect(&add_counters(this(), CounterKind::PlusOne, 1))])
    .card();

/// Sacrifices any land, with an upkeep trigger, so that a tapped and an untapped land of each
/// type were all it could choose from.
static UURG: CardDef = creature("Uurg, Spawn of Turg", "{B}{B}{G}", 1, 5)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&surveil(you(), 1)),
        Ability::activated(Cost::of(mana("{B}{G}"), &[CostPart::sacrifice(LAND)]))
            .effect(&gain_life(you(), 2)),
    ])
    .card();

/// Can be activated only with no cards in hand, when a player may have nothing else to do.
static FOOLS_TOME: CardDef = artifact("Fool's Tome", 4)
    .abilities(
        &[Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP]))
            .only_if(&Condition::Compare(
                Amount::Count(&hand_of(&Players::You)),
                Comparison::Equal,
                Amount::Fixed(0),
            ))
            .effect(&draw(you(), 1))],
    )
    .card();

/// Limits its controller alone to one spell each turn.
static MODERATION: CardDef = Face::EMPTY
    .named("Moderation")
    .types(Types::ENCHANTMENT)
    .cost(mana("{1}{W}{U}"))
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::SpellCap {
            spells: Filter::Any,
            limit: 1,
        },
        when: When::Never,
    })])
    .card();

/// Copies one of its controller's permanents each upkeep, which then shares its token's name.
static EXTRAVAGANT_REPLICATION: CardDef = Face::EMPTY
    .named("Extravagant Replication")
    .types(Types::ENCHANTMENT)
    .cost(mana("{4}{U}{U}"))
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Not(&LAND), YOURS]),
                )
                .other(),
            )
            .effect(&create_copy(you(), target())),
    ])
    .card();

/// Makes a copy of itself as it is cast for offspring, and targets one of its controller's
/// creatures as each enters.
static FINCH_FORMATION: CardDef = creature("Finch Formation", "{3}{U}", 2, 2)
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::offspring(),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(TargetKind::Permanent, YOUR_CREATURE))
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            )),
    ])
    .casting(&[CastingOption::Offspring(mana("{3}"))])
    .excepts(&[CopyException::ONE_ONE])
    .card();

/// Copied as it is cast, and targets one of its controller's permanents.
static REPLICATION_TECHNIQUE: CardDef = Face::EMPTY
    .named("Replication Technique")
    .types(Types::SORCERY)
    .cost(mana("{4}{U}"))
    .abilities(&[
        Ability::DEMONSTRATE,
        Ability::spell()
            .target(&TargetSpec::one(TargetKind::Permanent, YOURS))
            .effect(&create_copy(you(), target())),
    ])
    .card();

/// Targets a multicolored creature, of which each player had one of the same name.
static RADIANT_PURGE: CardDef = Face::EMPTY
    .named("Radiant Purge")
    .types(Types::INSTANT)
    .cost(mana("{1}{W}"))
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Multicolored]),
        ))
        .effect(&exile(target()))])
    .card();

/// Makes {C} itself, beside the tapped Powerstone token it creates.
static HALL_OF_TAGSIN: CardDef =
    Face::EMPTY
        .named("Hall of Tagsin")
        .types(Types::LAND)
        .abilities(&[
            Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
            Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP]))
                .effect(&create_tapped_tokens(you(), &POWERSTONE, 1)),
        ])
        .card()
        .creating(&[&POWERSTONE]);

/// Creates a tapped Powerstone token for each other creature, one of which spends their mana.
static GREAT_DESERT_PROSPECTOR: CardDef = creature("Great Desert Prospector", "{4}{W}", 3, 2)
    .abilities(&[when_enters(&create_tokens_arriving(
        you(),
        &POWERSTONE,
        Amount::Count(&Objects::Other(&permanents(YOUR_CREATURE))),
        Arrival::TAPPED,
    ))])
    .card()
    .creating(&[&POWERSTONE]);

/// Triggers as a creature attacks its controller.
static HISSING_MIASMA: CardDef = Face::EMPTY
    .named("Hissing Miasma")
    .types(Types::ENCHANTMENT)
    .cost(mana("{1}{B}{B}"))
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                TriggerEvent::Attacks,
                Subject::A(Filter::Types(Types::CREATURE)),
            )
            .attacking(Players::You)
        },
    )
    .effect(&lose_life(controller_of(that_card()), 1))])
    .card();

/// Applies only once its controller has cast a spell of a kind this turn.
static LEAPFROG: CardDef = creature("Leapfrog", "{2}{U}", 3, 1)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::CastSpellThisTurn(
            Players::You,
            &Filter::Types(Types::INSTANT.union(Types::SORCERY)),
        )),
        modifications: &[Modification::AddKeywords(Keywords::FLYING)],
    })])
    .card();

/// Targets up to two creatures, where each player had the same two.
static GHOSTFORM: CardDef = Face::EMPTY
    .named("Ghostform")
    .types(Types::SORCERY)
    .cost(mana("{1}{U}"))
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BeBlocked(target()),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        ))])
    .card();

/// Has each player sacrifice a land, after its own mana tapped one land of each type.
static RAZING_SNIDD: CardDef = creature("Razing Snidd", "{4}{B}{R}", 3, 3)
    .abilities(&[when_enters(&sacrifice_chosen(each_player(), LAND, 1))])
    .card();

static FIXTURES: &[&CardDef] = &[
    &FAVORABLE_WINDS,
    &BAG_END_BANQUET,
    &UTVARA_HELLKITE,
    &MANIFOLD_KEY,
    &KRARK_CLAN_ENGINEERS,
    &KULDOTHA_FORGEMASTER,
    &MIRE_SHADE,
    &UURG,
    &FOOLS_TOME,
    &MODERATION,
    &EXTRAVAGANT_REPLICATION,
    &FINCH_FORMATION,
    &REPLICATION_TECHNIQUE,
    &RADIANT_PURGE,
    &HALL_OF_TAGSIN,
    &GREAT_DESERT_PROSPECTOR,
    &HISSING_MIASMA,
    &LEAPFROG,
    &GHOSTFORM,
    &RAZING_SNIDD,
];

#[test]
fn every_generated_scenario_of_these_cards_plays() {
    let cards = Box::leak(Box::new(CardTable::overriding(&CARDS, FIXTURES)));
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
