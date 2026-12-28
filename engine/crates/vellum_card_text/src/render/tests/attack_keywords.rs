//! Exalted and battle cry as keyword lines and alone on a stack plate, and the plain "attacks
//! alone" trigger.

use crate::definition::{CardDef, Face, card};
use crate::effect::Players;
use crate::effect::build::gain_life;
use crate::phrases::creature_you_control;
use crate::render::{render, render_ability};
use crate::trigger::{Subject, Trigger};
use crate::{Ability, Condition, Types};

static PEST: CardDef = card(
    "Test Pest",
    &[Face {
        types: Types::CREATURE,
        power: Some(0),
        toughness: Some(1),
        abilities: &[Ability::battle_cry(), Ability::exalted()],
        ..Face::EMPTY
    }],
);

static ALONE: Trigger = Trigger::attacks_alone(Subject::A(creature_you_control()), Players::You);
static GAIN: crate::effect::Effect = gain_life(Players::You, 1);
static WATCHER: CardDef = card(
    "Test Watcher",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::triggered(&ALONE).effect(&GAIN)],
        ..Face::EMPTY
    }],
);

#[test]
fn exalted_and_battle_cry_are_their_keywords() {
    assert_eq!(
        render(&PEST),
        "Battle cry (Whenever this creature attacks, each other attacking creature gets +1/+0 until end of turn.)\n\
         Exalted (Whenever a creature you control attacks alone, that creature gets +1/+1 until end of turn.)"
    );
    assert_eq!(
        render_ability(&Ability::exalted()),
        "Exalted (Whenever a creature you control attacks alone, that creature gets +1/+1 until end of turn.)"
    );
    assert!(Ability::exalted().is_exalted() && !Ability::exalted().is_battle_cry());
    assert!(Ability::battle_cry().is_battle_cry() && !Ability::battle_cry().is_exalted());
}

/// Myriad's line, and its keyword alone in a copy exception that gives it (Muddle, the
/// Ever-Changing).
#[test]
fn myriad_is_its_keyword() {
    use crate::effect::build::{become_copy_except, target, this};
    use crate::{CopyChange, CopyException, ExceptIx, GrantIx, TargetSpec};
    static LEGION: CardDef = card(
        "Test Legion",
        &[Face::EMPTY
            .types(Types::CREATURE)
            .abilities(&[Ability::myriad()])
            .power_toughness(2, 2)],
    );
    static MIMIC: CardDef = card(
        "Test Mimic",
        &[Face::EMPTY
            .types(Types::CREATURE)
            .abilities(&[Ability::triggered(&Trigger::ATTACKS)
                .target(&TargetSpec::creature())
                .effect(&become_copy_except(this(), target(), ExceptIx::new(0)))])
            .grants(&[Ability::myriad()])
            .excepts(&[CopyException(&[CopyChange::Has(GrantIx::new(0))])])
            .power_toughness(2, 2)],
    );
    assert_eq!(
        render(&LEGION),
        "Myriad (Whenever this creature attacks, for each opponent other than defending player, you \
         may create a token that's a copy of this creature that's tapped and attacking that player \
         or a planeswalker they control. Exile the tokens at end of combat.)"
    );
    assert_eq!(
        render(&MIMIC),
        "Whenever this creature attacks, this creature becomes a copy of target creature, except it has myriad."
    );
    assert!(Ability::myriad().is_myriad() && !Ability::battle_cry().is_myriad());
}

#[test]
fn a_plain_attacks_alone_trigger_says_so() {
    assert_eq!(
        render(&WATCHER),
        "Whenever a creature you control attacks alone, you gain 1 life."
    );
}

/// Guardians of Oboro's "Modified creatures you control can attack as though they didn't have
/// defender": a plural group, so the verb clause says "they", not "each ... it".
#[test]
fn modified_creatures_attack_as_though_they_had_no_defender() {
    use crate::phrases::attack_despite_defender;
    use crate::{Filter, Objects, Zone};
    static RULE: crate::RuleChange = attack_despite_defender(Objects::All {
        zone: Zone::Battlefield,
        filter: Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Modified,
        ]),
    });
    assert_eq!(
        render_ability(&Ability::rule_change(&RULE)),
        "Modified creatures you control can attack as though they didn't have defender."
    );
}

/// Blessed Hippogriff's "target attacking creature without flying": a creature lacking one
/// keyword is "without flying", not "that isn't a permanent with flying".
#[test]
fn a_target_without_a_keyword_renders_as_without() {
    use crate::effect::build::{modify, target};
    use crate::{Duration, Filter, Keywords, Modification, TargetKind, TargetSpec};
    static EFFECT: crate::Effect = modify(
        target(),
        &[Modification::AddKeywords(Keywords::FLYING)],
        Duration::EndOfTurn,
    );
    static SPEC: TargetSpec = TargetSpec::one(
        TargetKind::Permanent,
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Attacking,
            Filter::Not(&Filter::Keywords(Keywords::FLYING)),
        ]),
    );
    let ability = Ability::spell().target(&SPEC).effect(&EFFECT);
    assert_eq!(
        render_ability(&ability),
        "Target attacking creature without flying gains flying until end of turn."
    );
}

/// Pack tactics is printed before its ability, which its condition alone tells.
#[test]
fn pack_tactics_says_the_total_power_attacked_with() {
    static PACK: Ability = crate::phrases::pack_tactics(&GAIN);
    assert_eq!(
        render_ability(&PACK),
        "Pack tactics — Whenever this permanent attacks, if you attacked with creatures with total \
         power 6 or greater this combat, you gain 1 life."
    );
}

/// Said of the trigger event itself, the total power is no pack tactics.
#[test]
fn an_attack_with_enough_power_is_said_of_the_event() {
    static FIRST: Ability = Ability::triggered(&const { Trigger::attack(Players::You) })
        .triggers_while(&Condition::AttackedWithTotalPower(Players::You, 12))
        .first_time_each_turn()
        .effect(&GAIN);
    assert_eq!(
        render_ability(&FIRST),
        "Whenever you attack with creatures with total power 12 or greater for the first time each \
         turn, you gain 1 life."
    );
}
