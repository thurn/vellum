//! A rule about a set of creatures that compares them with an amount, which only a resolving
//! effect counts, and what mana that an instruction adds may give the spell it is spent on.

use super::checked;
use crate::ability::Ability;
use crate::check::{Checked, Malformed};
use crate::continuous::{Duration, Modification};
use crate::counter::CounterKind;
use crate::definition::{CardDef, Face, Shape};
use crate::effect::build::{add_restricted_mana_of_one_of, change_rule, draw, permanents, you};
use crate::effect::{Amount, Comparison, Effect, Objects};
use crate::filter::{Filter, Stat, StatValue};
use crate::ids::ZoneSet;
use crate::index::AbilityIx;
use crate::trigger::Trigger;
use crate::{
    AlsoPays, Colors, Governed, Keywords, ManaRestriction, Players, Rider, RuleChange, When,
};

static COUNTERS: Amount = Amount::Counters(Objects::This, CounterKind::PlusOne);
static SMALL_CANT_BLOCK: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::Block(permanents(Filter::stat(
        Stat::Power,
        Comparison::AtMost,
        StatValue::Amount(&COUNTERS),
    ))),
    when: When::Never,
};

/// "Creatures with power less than or equal to that number can't block this turn" keeps the number
/// its effect counted, and a static ability has nothing that keeps one.
#[test]
fn only_a_resolving_effect_compares_creatures_that_cant_block_with_an_amount() {
    static STARTED: [Ability; 1] = [Ability::triggered(&Trigger::ENTERS)
        .effect(&change_rule(&SMALL_CANT_BLOCK, Duration::EndOfTurn))];
    static ALWAYS: [Ability; 1] = [Ability::rule_change(&SMALL_CANT_BLOCK)];
    assert_eq!(checked(&STARTED), Ok(()));
    assert!(matches!(checked(&ALWAYS), Err(Malformed::StatValue(_))));
}

/// Mana for anything whose spell has `rider` happen to it.
const fn with(rider: Rider) -> ManaRestriction {
    ManaRestriction {
        cast: Filter::Any,
        from: ZoneSet::ALL,
        also: AlsoPays::Everything,
        rider: Some(rider),
    }
}

const fn gains(modifications: &'static [Modification]) -> ManaRestriction {
    with(Rider::Gains {
        spells: Filter::Any,
        modifications,
        duration: Duration::Indefinite,
    })
}

/// What the check says of an enters ability that adds mana under `restriction`, on a face that
/// grants riot and has a reflexive ability after that one.
fn adding(restriction: ManaRestriction) -> Checked {
    static RIOT: [Ability; 1] = [Ability::riot()];
    static DRAW: Effect = draw(you(), 1);
    let restriction = Box::leak(Box::new(restriction));
    let effect = Box::leak(Box::new(add_restricted_mana_of_one_of(
        you(),
        Colors::ALL,
        Amount::Fixed(1),
        restriction,
    )));
    let abilities = Box::leak(Box::new([
        Ability::triggered(&Trigger::ENTERS).effect(effect),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&DRAW),
    ]));
    let face: &'static Face = Box::leak(Box::new(Face::EMPTY.abilities(abilities).grants(&RIOT)));
    CardDef {
        name: "Test",
        shape: Shape::Single,
        faces: std::slice::from_ref(face),
        tokens: &[],
    }
    .check()
}

const FIRST_GRANT: &[Modification] = &[Modification::grant(0)];
/// The face grants one ability, so it has no second.
const SECOND_GRANT: &[Modification] = &[Modification::grant(1)];

#[test]
fn mana_an_instruction_adds_gives_a_spell_keywords_or_abilities_of_the_face() {
    assert_eq!(
        adding(gains(&[Modification::AddKeywords(Keywords::HASTE)])),
        Ok(())
    );
    assert_eq!(adding(gains(FIRST_GRANT)), Ok(()));
    assert_eq!(adding(gains(SECOND_GRANT)), Err(Malformed::Grant));
    assert!(matches!(
        adding(gains(&[Modification::LoseAllAbilities])),
        Err(Malformed::NotYet(_))
    ));
}

#[test]
fn mana_an_instruction_adds_triggers_only_a_reflexive_ability_of_the_face() {
    let triggers = |ability| {
        adding(with(Rider::Triggers {
            spells: Filter::Any,
            ability: AbilityIx::new(ability),
        }))
    };
    // The face's first ability is the enters ability, and its second is reflexive.
    assert_eq!(triggers(0), Err(Malformed::Delayed));
    assert_eq!(triggers(1), Ok(()));
}
