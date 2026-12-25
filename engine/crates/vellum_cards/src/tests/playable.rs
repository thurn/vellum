//! Cards whose generated scenarios once stopped at a position the generator had built wrongly:
//! a choice between objects of one name, or an assertion the position made false. Each fixture
//! has the abilities of the real card it is named for, which may have no file yet.

use vellum_card::prelude::*;
use vellum_card::{
    AlsoPays, CardDef, Face, ManaRestriction, Subject, Subtype, Subtypes, TargetKind, Term,
    TriggerEvent, ZoneSet,
};
use vellum_card_shared::tokens::{FOOD, POWERSTONE};
use vellum_engine::card::{Colors, ManaColor as Kind};
use vellum_engine::{CardTable, DecisionKind, TurnStep};
use vellum_scenario::{Action, P0, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve};

use crate::{CARDS, names, props};
use vellum_cards::derive;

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

/// Discards a card for mana, after a price in mana.
static BOG_WITCH: CardDef = creature("Bog Witch", "{2}{B}", 1, 1)
    .abilities(&[Ability::mana(
        Cost::of(
            mana("{B}"),
            &[CostPart::TAP, CostPart::discard(Filter::Any)],
        ),
        ManaSet::of(ManaColor::Black, 3),
    )])
    .card();

/// Discards a card for mana, as often as its controller has one.
static SKIRGE_FAMILIAR: CardDef = creature("Skirge Familiar", "{4}{B}", 3, 2)
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::mana(
        Cost::of_parts(&[CostPart::discard(Filter::Any)]),
        ManaSet::one(ManaColor::Black),
    )])
    .card();

/// Discards a card and sacrifices itself for mana.
static OVEREAGER_APPRENTICE: CardDef = creature("Overeager Apprentice", "{2}{B}", 1, 2)
    .abilities(&[Ability::mana(
        Cost::of_parts(&[CostPart::discard(Filter::Any), CostPart::SACRIFICE]),
        ManaSet::of(ManaColor::Black, 3),
    )])
    .card();

/// Exiles a card from its controller's hand for two mana of one of two colors.
static CADAVEROUS_BLOOM: CardDef = Face::EMPTY
    .named("Cadaverous Bloom")
    .types(Types::ENCHANTMENT)
    .cost(mana("{3}{B}{G}"))
    .abilities(&[Ability::mana(
        Cost::of_parts(&[CostPart::exile(1, Zone::Hand, Filter::Any)]),
        ManaSet {
            colors: (1 << ManaColor::Black.index()) | (1 << ManaColor::Green.index()),
            amount: 2,
        },
    )])
    .card();

/// Sacrifices a Forest for three mana, each of either of two colors.
const fn sacrifices_a_forest() -> Ability {
    const RED_OR_GREEN: u8 = (1 << ManaColor::Red.index()) | (1 << ManaColor::Green.index());
    Ability::mana_of(
        Cost::of_parts(
            &const {
                [
                    CostPart::TAP,
                    CostPart::sacrifice(Filter::Subtype(Subtype::Forest)),
                ]
            },
        ),
        &const { [Term::each_of(RED_OR_GREEN, 3)] },
    )
}
static GOBLIN_CLEARCUTTER: CardDef = creature("Goblin Clearcutter", "{3}{R}", 3, 3)
    .abilities(&[sacrifices_a_forest()])
    .card();
static ORCISH_LUMBERJACK: CardDef = creature("Orcish Lumberjack", "{R}", 1, 1)
    .abilities(&[sacrifices_a_forest()])
    .card();

/// Sacrifices a permanent for as much mana as its mana value.
const fn sacrifices_for_its_value(part: &'static [CostPart], terms: &'static [Term]) -> Ability {
    Ability::mana_of(Cost::of_parts(part), terms)
}
static PRIEST_OF_YAWGMOTH: CardDef = creature("Priest of Yawgmoth", "{1}{B}", 1, 2)
    .abilities(&[sacrifices_for_its_value(
        &[CostPart::TAP, CostPart::sacrifice(ARTIFACT)],
        &[Term::counted(
            ManaColor::Black,
            Amount::ManaValue(Objects::Paid(CostAction::Sacrifice)),
        )],
    )])
    .card();
static ILLUMINOR_SZERAS: CardDef = Face::EMPTY
    .named("Illuminor Szeras")
    .types(Types::ARTIFACT.union(Types::CREATURE))
    .cost(mana("{2}{B}"))
    .power_toughness(3, 3)
    .abilities(&[sacrifices_for_its_value(
        &[
            CostPart::TAP,
            CostPart::sacrifice_another(Filter::Types(Types::CREATURE)),
        ],
        &[Term::counted(
            ManaColor::Black,
            Amount::ManaValue(Objects::Paid(CostAction::Sacrifice)),
        )],
    )])
    .card();
/// The mana may be spent only on artifacts.
static SLOBAD: CardDef = creature("Slobad, Iron Goblin", "{2}{R}", 3, 3)
    .subtypes(Subtypes::of(&[Subtype::Goblin]))
    .abilities(&[sacrifices_for_its_value(
        &[CostPart::TAP, CostPart::sacrifice(ARTIFACT)],
        &[Term::counted(
            ManaColor::Red,
            Amount::ManaValue(Objects::Paid(CostAction::Sacrifice)),
        )],
    )
    .spent_only(&ManaRestriction {
        cast: ARTIFACT,
        from: ZoneSet::ALL,
        also: AlsoPays::AbilitiesOf(&ARTIFACT),
        rider: None,
    })])
    .card();

/// Sacrifices another Goblin for one mana of each of two colors.
static BOLGS_COMPANY: CardDef = creature("Bolg's Company", "{B}{R}", 2, 2)
    .subtypes(Subtypes::of(&[Subtype::Goblin]))
    .abilities(&[Ability::mana_of(
        Cost::of_parts(&[
            CostPart::TAP,
            CostPart::sacrifice_another(Filter::Subtype(Subtype::Goblin)),
        ]),
        &[Term::one(ManaColor::Black), Term::one(ManaColor::Red)],
    )])
    .card();

/// Sacrifices a creature for mana after a price in mana, beside another ability that does so for
/// its effect.
static TRANSMOGRANT_ALTAR: CardDef = artifact("Transmogrant Altar", 3)
    .abilities(&[
        Ability::mana(
            Cost::of(
                mana("{B}"),
                &[
                    CostPart::TAP,
                    CostPart::sacrifice(Filter::Types(Types::CREATURE)),
                ],
            ),
            ManaSet::of(ManaColor::Colorless, 3),
        ),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[
                CostPart::TAP,
                CostPart::sacrifice(Filter::Types(Types::CREATURE)),
            ],
        ))
        .as_a_sorcery()
        .effect(&create_tokens(you(), &FOOD, 1)),
    ])
    .card()
    .creating(&[&FOOD]);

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
    &BOG_WITCH,
    &SKIRGE_FAMILIAR,
    &OVEREAGER_APPRENTICE,
    &CADAVEROUS_BLOOM,
    &GOBLIN_CLEARCUTTER,
    &ORCISH_LUMBERJACK,
    &PRIEST_OF_YAWGMOTH,
    &ILLUMINOR_SZERAS,
    &SLOBAD,
    &BOLGS_COMPANY,
    &TRANSMOGRANT_ALTAR,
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

const MAIN: Scenario = Scenario::new("").at(1, P0, TurnStep::PrecombatMain);
/// A creature spell that costs {2}{B}.
const BLACK_SPELL: &str = props::FLASH_CREATURE.card;
/// A creature spell that costs {1}{G}.
const GREEN_SPELL: &str = props::GREEN_CREATURE.card;

const BLOOM: &str = "Cadaverous Bloom";
const FAMILIAR: &str = "Skirge Familiar";
const WITCH: &str = "Bog Witch";
const PRIEST: &str = "Priest of Yawgmoth";
const ALTAR: &str = "Transmogrant Altar";
const LUMBERJACK: &str = "Orcish Lumberjack";

/// Pays with the first plan, where another activation is offered too.
const PAYS: Action = ME.answers(DecisionKind::PaymentPlan, Pick::Plan { i: 0 });

/// Mana abilities that give a chosen object pay for a spell, each with several it could give.
const PAYMENTS: &[Scenario] = &[
    MAIN.titled("Cadaverous Bloom exiles the card its controller chooses to pay {1}{G}")
        .battlefield(P0, &[BLOOM])
        .hand(P0, &[GREEN_SPELL, names::PLAINS, names::ISLAND])
        .actions(&[
            ME.casts(GREEN_SPELL),
            ME.picks(names::ISLAND),
            ME.chooses_color(Colors::GREEN),
            PAYS,
            Resolve,
            ME.controls(GREEN_SPELL, 1),
            ME.has(Zone::Exile, names::ISLAND, 1),
            ME.has(Zone::Hand, names::PLAINS, 1),
        ]),
    MAIN.titled("Skirge Familiar discards two of three cards beside a Swamp")
        .battlefield(P0, &[FAMILIAR, names::SWAMP])
        .hand(
            P0,
            &[BLACK_SPELL, names::PLAINS, names::ISLAND, names::FOREST],
        )
        .actions(&[
            ME.casts(BLACK_SPELL),
            ME.picks(names::ISLAND),
            ME.picks(names::PLAINS),
            PAYS,
            Resolve,
            ME.controls(BLACK_SPELL, 1),
            ME.has(Zone::Graveyard, names::ISLAND, 1),
            ME.has(Zone::Graveyard, names::PLAINS, 1),
            ME.has(Zone::Hand, names::FOREST, 1),
        ]),
    MAIN.titled("Bog Witch turns {B} and a card into {B}{B}{B} for a spell")
        .battlefield(P0, &[WITCH, names::SWAMP])
        .hand(P0, &[BLACK_SPELL, names::PLAINS, names::ISLAND])
        .actions(&[
            ME.activates(WITCH, 0),
            ME.picks(names::ISLAND),
            ME.mana(Kind::Black, 3),
            ME.tapped(names::SWAMP, 1),
            ME.casts(BLACK_SPELL),
            Resolve,
            ME.controls(BLACK_SPELL, 1),
            ME.has(Zone::Graveyard, names::ISLAND, 1),
        ]),
    MAIN.titled("Priest of Yawgmoth sacrifices the artifact whose mana value pays {2}{B}")
        .battlefield(P0, &[PRIEST, props::EQUIPMENT.card, ALTAR])
        .hand(P0, &[BLACK_SPELL])
        .actions(&[
            ME.casts(BLACK_SPELL),
            Resolve,
            ME.controls(BLACK_SPELL, 1),
            ME.controls(props::EQUIPMENT.card, 1),
            ME.controls(ALTAR, 0),
        ]),
    MAIN.titled("Orcish Lumberjack adds each of three mana in either color")
        .battlefield(P0, &[LUMBERJACK, names::FOREST, names::FOREST])
        // Something for red mana to pay for, so that player 0 keeps priority.
        .hand(P0, &[props::EQUIPMENT.card])
        .actions(&[
            ME.activates(LUMBERJACK, 0),
            ME.chooses_color(Colors::RED),
            ME.chooses_color(Colors::GREEN),
            ME.chooses_color(Colors::RED),
            ME.mana(Kind::Red, 2),
            ME.mana(Kind::Green, 1),
            ME.controls(names::FOREST, 1),
        ]),
];

#[test]
fn mana_abilities_that_give_a_chosen_object_pay_for_spells() {
    let cards = Box::leak(Box::new(CardTable::overriding(&CARDS, FIXTURES)));
    let wrong: Vec<String> = (PAYMENTS.iter())
        .filter_map(|scenario| {
            let failure = vellum_scenario::run(cards, scenario).err()?;
            Some(format!("{}: {failure:?}", scenario.name))
        })
        .collect();
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
