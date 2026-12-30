//! Regressions for cards the card table once refused, and for cards that target several objects at
//! once, for which no position had enough. Each fixture has the abilities of the real card it is
//! named for, which may have no file yet.

use vellum_card::prelude::*;
use vellum_card::{CardDef, Face, TargetKind};

use super::unplayed::assert_told_apart;

const CREATURE: Filter = Filter::Types(Types::CREATURE);
const YOURS: Filter = Filter::Whose(&Players::You);
const YOUR_CREATURES: Filter = Filter::All(&[CREATURE, YOURS]);
const YOUR_LANDS: Objects = permanents(Filter::All(&[Filter::Types(Types::LAND), YOURS]));

const fn face(name: &'static str, types: Types, cost: &str) -> Face {
    Face::EMPTY.named(name).types(types).cost(mana(cost))
}

const fn creature(name: &'static str, cost: &str, power: i8, toughness: i8) -> Face {
    face(name, Types::CREATURE, cost).power_toughness(power, toughness)
}

/// A mana ability with a price that sacrifices its source without {T}.
static COAL_GOLEM: CardDef = creature("Coal Golem", "{5}", 3, 3)
    .types(Types::ARTIFACT.union(Types::CREATURE))
    .abilities(&[Ability::mana(
        Cost::of(mana("{3}"), &[CostPart::SACRIFICE]),
        ManaSet::of(ManaColor::Red, 3),
    )])
    .card();

/// The same with mana of three colors.
static CROSISS_ATTENDANT: CardDef = creature("Crosis's Attendant", "{5}", 3, 3)
    .types(Types::ARTIFACT.union(Types::CREATURE))
    .abilities(&[Ability::mana_of(
        Cost::of(mana("{1}"), &[CostPart::SACRIFICE]),
        &[
            Term::one(ManaColor::Blue),
            Term::one(ManaColor::Black),
            Term::one(ManaColor::Red),
        ],
    )])
    .card();

/// Reduces the cost of multicolored spells.
static URZAS_FILTER: CardDef = face("Urza's Filter", Types::ARTIFACT, "{4}")
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::EachPlayer,
        Filter::Multicolored,
        SpellCost::Less(2),
    ))])
    .card();

/// Reduces the cost of spells from a mana value up.
static KROSAN_DROVER: CardDef = creature("Krosan Drover", "{3}{G}", 2, 2)
    .abilities(&[Ability::rule_change(&RuleChange::spell_costs(
        Players::You,
        Filter::All(&[CREATURE, mana_value_at_least(6)]),
        SpellCost::Less(2),
    ))])
    .card();

/// Counts basic land types, on the battlefield and off it.
static AVEN_TRAILBLAZER: CardDef = creature("Aven Trailblazer", "{2}{W}", 2, 0)
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[toughness_is(&Amount::Distinct(
            Quality::BasicLandType,
            &YOUR_LANDS,
        ))],
    })
    .domain()])
    .card();

/// Counts the names of lands.
static AWAKENED_AMALGAM: CardDef = creature("Awakened Amalgam", "{4}", 0, 0)
    .types(Types::ARTIFACT.union(Types::CREATURE))
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[pt_are(
            &Amount::Distinct(Quality::Name, &YOUR_LANDS),
            &Amount::Distinct(Quality::Name, &YOUR_LANDS),
        )],
    })])
    .card();

/// Finds its creatures by whether they entered this turn.
static DEATHLEAPER: CardDef = creature("Deathleaper, Terror Weapon", "{2}{R}{G}", 4, 4)
    .keywords(Keywords::FLASH.union(Keywords::HASTE))
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[CREATURE, YOURS, Filter::EnteredThisTurn])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::DOUBLE_STRIKE)],
    })])
    .card();

/// Limits spells while it is a creature that may attack and die.
static ARCHON_OF_EMERIA: CardDef = creature("Archon of Emeria", "{2}{W}", 2, 3)
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::EachPlayer,
        what: Governed::SpellCap {
            spells: Filter::Any,
            limit: 1,
        },
        when: When::Never,
    })])
    .card();

/// Needs two cards in its caster's graveyard.
static RESTOCK: CardDef = face("Restock", Types::SORCERY, "{3}{G}{G}")
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly(2, TargetKind::GraveyardCard, YOURS))
        .effect(&sequence(&[return_to_hand(target()), exile(this())]))])
    .card();

/// Needs two creatures of its caster's.
static WINDBORNE_CHARGE: CardDef = face("Windborne Charge", Types::SORCERY, "{2}{W}{W}")
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly(
            2,
            TargetKind::Permanent,
            YOUR_CREATURES,
        ))
        .effect(&modify(
            target(),
            &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::FLYING),
            ],
            Duration::EndOfTurn,
        ))])
    .card();

/// Needs six permanents that are no lands.
static AETHER_GALE: CardDef = face("Aether Gale", Types::SORCERY, "{3}{U}{U}")
    .abilities(&[Ability::spell()
        .target(&TargetSpec::exactly(
            6,
            TargetKind::Permanent,
            Filter::Not(&Filter::Types(Types::LAND)),
        ))
        .effect(&return_to_hand(target()))])
    .card();

#[test]
fn cards_the_table_refused_have_no_survivors() {
    static FIXTURES: &[&CardDef] = &[
        &COAL_GOLEM,
        &CROSISS_ATTENDANT,
        &URZAS_FILTER,
        &KROSAN_DROVER,
        &AVEN_TRAILBLAZER,
        &AWAKENED_AMALGAM,
        &DEATHLEAPER,
        &ARCHON_OF_EMERIA,
    ];
    assert_told_apart(FIXTURES);
}

#[test]
fn spells_with_several_targets_have_no_survivors() {
    static FIXTURES: &[&CardDef] = &[&RESTOCK, &WINDBORNE_CHARGE, &AETHER_GALE];
    assert_told_apart(FIXTURES);
}
