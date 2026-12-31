//! "Can't be blocked by", "except by" and "by more than" ([`crate::Governed::BlockedBy`]):
//! each form as a creature's static ability, said of other creatures, and from a resolving
//! spell for a turn.

use super::render_creature_rule;
use crate::continuous::{BlockedBy, Duration, RuleChange};
use crate::definition::{CardDef, Face, card};
use crate::effect::{Effect, Objects};
use crate::filter::Filter;
use crate::filter::stat::power_at_most;
use crate::ids::Zone;
use crate::phrases::blocked_by;
use crate::render::{render, render_ability};
use crate::target::TargetSpec;
use crate::{Ability, Keywords, Subtype, Types};

#[test]
fn each_form_renders_as_oracle_prints_it() {
    static WALLS: RuleChange = blocked_by(
        Objects::This,
        BlockedBy::Matching(&Filter::Subtype(Subtype::Wall)),
    );
    static SMALL: RuleChange = blocked_by(Objects::This, BlockedBy::Matching(&power_at_most(2)));
    static FLIERS: RuleChange = blocked_by(
        Objects::This,
        BlockedBy::OnlyMatching(&Filter::Keywords(Keywords::FLYING)),
    );
    static ONE: RuleChange = blocked_by(Objects::This, BlockedBy::AtMost(1));
    static TWO: RuleChange = blocked_by(Objects::This, BlockedBy::AtMost(2));
    static THREE: RuleChange = blocked_by(Objects::This, BlockedBy::AtLeast(3));
    assert_eq!(
        render_creature_rule(&WALLS),
        "This creature can't be blocked by Walls."
    );
    assert_eq!(
        render_creature_rule(&SMALL),
        "This creature can't be blocked by creatures with power 2 or less."
    );
    assert_eq!(
        render_creature_rule(&FLIERS),
        "This creature can't be blocked except by creatures with flying."
    );
    assert_eq!(
        render_creature_rule(&ONE),
        "This creature can't be blocked by more than one creature."
    );
    assert_eq!(
        render_creature_rule(&TWO),
        "This creature can't be blocked by more than two creatures."
    );
    assert_eq!(
        render_creature_rule(&THREE),
        "This creature can't be blocked except by three or more creatures."
    );
}

#[test]
fn said_of_other_creatures_it_names_them() {
    static YOURS: RuleChange = blocked_by(
        Objects::All {
            zone: Zone::Battlefield,
            filter: crate::phrases::creature_you_control(),
        },
        BlockedBy::GreaterPower,
    );
    assert_eq!(
        render_creature_rule(&YOURS),
        "Creatures you control can't be blocked by creatures with greater power."
    );
}

#[test]
fn a_resolved_restriction_lasts_this_turn() {
    static CREATURE: TargetSpec = TargetSpec::permanent(Filter::Types(Types::CREATURE));
    static ONE: RuleChange =
        blocked_by(Objects::Target(crate::SpecIx::new(0)), BlockedBy::AtMost(1));
    static THIS_TURN: Effect = Effect::ChangeRule {
        rule: &ONE,
        duration: Duration::EndOfTurn,
    };
    assert_eq!(
        render_ability(&Ability::spell().target(&CREATURE).effect(&THIS_TURN)),
        "Target creature can't be blocked this turn by more than one creature."
    );
}

/// The restriction by the attacker's own power reads as a sentence about the blockers.
#[test]
fn weaker_creatures_cant_block_it() {
    static STRONGER: RuleChange = blocked_by(Objects::This, BlockedBy::LesserPower);
    assert_eq!(
        render_creature_rule(&STRONGER),
        "Creatures with power less than this creature's power can't block it."
    );
}

/// The restriction by the power of the permanent that says it names the attackers last.
#[test]
fn creatures_weaker_than_this_cant_block_yours() {
    static YOURS: RuleChange = blocked_by(
        Objects::All {
            zone: Zone::Battlefield,
            filter: crate::phrases::creature_you_control(),
        },
        BlockedBy::SourceLesserPower,
    );
    assert_eq!(
        render_creature_rule(&YOURS),
        "Creatures with power less than this creature's power can't block creatures you control."
    );
}

/// How many may block is counted for each attacker, so Oracle says "each creature".
#[test]
fn a_count_of_blockers_is_said_of_each_attacker() {
    static LARGE: Filter = Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&crate::Players::You),
        crate::filter::stat::power_at_least(4),
    ]);
    static ONE: RuleChange = blocked_by(
        Objects::All {
            zone: Zone::Battlefield,
            filter: LARGE,
        },
        BlockedBy::AtMost(1),
    );
    assert_eq!(
        render_creature_rule(&ONE),
        "Each creature you control with power 4 or greater can't be blocked by more than one \
         creature."
    );
}

/// The pair of rules that keeps a creature's combat among one creature type is one sentence,
/// on a creature and in the quoted ability of a token.
#[test]
fn blocking_and_blocked_by_one_type_is_one_sentence() {
    static SPIRITS: Filter = Filter::Subtype(Subtype::Spirit);
    static WALLS: Filter = Filter::Subtype(Subtype::Wall);
    static BLOCKED: RuleChange = blocked_by(Objects::This, BlockedBy::OnlyMatching(&SPIRITS));
    const fn blocks_only(attackers: &'static Filter) -> RuleChange {
        RuleChange {
            players: crate::Players::You,
            what: crate::Governed::BlocksOnly {
                blockers: Objects::This,
                attackers,
            },
            when: crate::When::AsUsual,
        }
    }
    static BLOCKS: RuleChange = blocks_only(&SPIRITS);
    static BLOCKS_WALLS: RuleChange = blocks_only(&WALLS);
    static FACES: [Face; 2] = [
        Face {
            power: Some(1),
            toughness: Some(1),
            ..Face::EMPTY
        }
        .types(Types::CREATURE)
        .subtypes(crate::Subtypes::of(&[Subtype::Spirit]))
        .abilities(&[
            Ability::rule_change(&BLOCKED),
            Ability::rule_change(&BLOCKS).in_paragraph_before(),
        ]),
        Face::EMPTY.types(Types::CREATURE).abilities(&[
            Ability::rule_change(&BLOCKED),
            Ability::rule_change(&BLOCKS_WALLS).in_paragraph_before(),
        ]),
    ];
    static TOKEN: CardDef = card("Spirit Token", FACES.split_at(1).0);
    static OTHER: CardDef = card("Test Fighter", FACES.split_at(1).1);
    static CREATE: Effect = crate::effect::build::create_tokens(crate::Players::You, &TOKEN, 1);
    assert_eq!(
        render(&TOKEN),
        "This creature can't block or be blocked by non-Spirit creatures."
    );
    assert_eq!(
        render_ability(&Ability::spell().effect(&CREATE)),
        "Create a 1/1 colorless Spirit creature token with \"This token can't block or be blocked \
         by non-Spirit creatures.\""
    );
    // Two different types stay two rules.
    assert_eq!(
        render(&OTHER),
        "This creature can't be blocked except by Spirits and this creature can block only \
         Wall creatures."
    );
}

/// "This creature can't block Humans." and "... can't block creatures with power 2 or less.":
/// blocking only the creatures outside a quality.
#[test]
fn blocking_only_the_others_is_cant_block() {
    const fn blocks_only(attackers: &'static Filter) -> RuleChange {
        RuleChange {
            players: crate::Players::You,
            what: crate::Governed::BlocksOnly {
                blockers: Objects::This,
                attackers,
            },
            when: crate::When::AsUsual,
        }
    }
    static SMALL: Filter = power_at_most(2);
    static HUMANS: Filter = Filter::Subtype(Subtype::Human);
    static NOT_SMALL: RuleChange = blocks_only(&Filter::Not(&SMALL));
    static NOT_HUMAN: RuleChange = blocks_only(&Filter::Not(&HUMANS));
    assert_eq!(
        render_creature_rule(&NOT_SMALL),
        "This creature can't block creatures with power 2 or less."
    );
    assert_eq!(
        render_creature_rule(&NOT_HUMAN),
        "This creature can't block Humans."
    );
}

#[test]
fn a_quality_of_the_defending_players_lands_is_landwalk() {
    static ARTIFACT_LAND: Filter =
        Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Types(Types::LAND)]);
    static WALK: RuleChange = blocked_by(
        Objects::This,
        BlockedBy::DefendingPlayerControls(&ARTIFACT_LAND),
    );
    // A creature's own landwalk is printed as a keyword, as in Livonya Silone's "legendary
    // landwalk".
    assert_eq!(render_creature_rule(&WALK), "Artifact landwalk.");
}

/// CR 702.14a: a land type with no landwalk keyword of its own still makes one, which stands alone
/// on the creature that has it.
#[test]
fn a_land_type_of_the_defending_players_lands_is_landwalk() {
    static DESERT: Filter =
        Filter::All(&[Filter::Types(Types::LAND), Filter::Subtype(Subtype::Desert)]);
    static WALK: RuleChange =
        blocked_by(Objects::This, BlockedBy::DefendingPlayerControls(&DESERT));
    static EQUIPPED: RuleChange = blocked_by(
        Objects::AttachedTo,
        BlockedBy::DefendingPlayerControls(&DESERT),
    );
    assert_eq!(render_creature_rule(&WALK), "Desertwalk.");
    assert_eq!(
        render_creature_rule(&EQUIPPED),
        "The permanent it's attached to has desertwalk."
    );
}
