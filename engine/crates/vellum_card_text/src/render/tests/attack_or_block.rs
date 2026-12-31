//! "Can't attack or block" as Pacifism and Blind-Spot Giant say it: of the creature an Aura
//! enchants, and of the creature itself with the condition that lifts the ban after "unless".

use super::{one_face, render};
use crate::effect::build::permanents;
use crate::prelude::*;
use crate::prelude::{
    Ability, Amount, CardDef, Colors, Comparison, Condition, CostPart, Face, Filter, Governed,
    Objects, Players, RuleChange, Subtype, Subtypes, TargetSpec, Types, When, Zone,
};
use crate::render::render_ability;

/// Pacifism's "Enchanted creature can't attack or block." (its enchant line aside).
#[test]
fn an_aura_bans_the_creature_it_enchants_from_attacking_and_blocking() {
    static BAN: RuleChange = RuleChange {
        players: Players::You,
        what: Governed::AttackOrBlock(Objects::AttachedTo),
        when: When::Never,
    };
    static AURA: CardDef = one_face(
        "Test Aura",
        &[Face::EMPTY
            .types(Types::ENCHANTMENT)
            .subtypes(Subtypes::of(&[Subtype::Aura]))
            .abilities(&[
                Ability::spell().target(&TargetSpec::creature()),
                Ability::rule_change(&BAN),
            ])],
    );
    assert_eq!(
        render(&AURA),
        "Enchant creature\nEnchanted creature can't attack or block."
    );
}

#[test]
fn an_aura_grants_an_attack_trigger_to_the_enchanted_creature() {
    static AURA: CardDef = one_face(
        "Test Aura",
        &[Face::EMPTY
            .types(Types::ENCHANTMENT)
            .subtypes(Subtypes::of(&[Subtype::Aura]))
            .abilities(&[
                Ability::spell().target(&TargetSpec::creature()),
                Ability::static_ability(&LayerSpec {
                    affected: Objects::AttachedTo,
                    condition: None,
                    modifications: &[Modification::ModifyPt(1, 1), Modification::grant(0)],
                }),
            ])
            .grants(&[whenever_attacks(&scry(Players::You, 1))])],
    );
    let said = render(&AURA);
    assert!(
        said.contains("Whenever this creature attacks, scry 1."),
        "{said}"
    );
}

/// Blind-Spot Giant's "This creature can't attack or block unless you control another
/// Giant.": the ban holds while the negated condition does.
#[test]
fn a_negated_condition_on_a_ban_reads_unless() {
    static BAN: RuleChange = RuleChange {
        players: Players::You,
        what: Governed::AttackOrBlock(Objects::This),
        when: When::Never,
    };
    static GIANTS: Objects = Objects::All {
        zone: Zone::Battlefield,
        filter: Filter::All(&[
            Filter::Subtype(Subtype::Giant),
            Filter::Whose(&Players::You),
        ]),
    };
    static NO_OTHER_GIANT: Condition = Condition::Not(&Condition::Compare(
        Amount::Count(&Objects::Other(&GIANTS)),
        Comparison::AtLeast,
        Amount::Fixed(1),
    ));
    static GIANT: CardDef = one_face(
        "Test Giant",
        &[Face::EMPTY
            .types(Types::CREATURE)
            .abilities(&[Ability::rule_change(&BAN).only_if(&NO_OTHER_GIANT)])],
    );
    assert_eq!(
        render(&GIANT),
        "This creature can't attack or block unless you control another Giant."
    );
}

/// "Whenever a creature you control attacks or blocks, it gets +X/+X until end of turn, where X is
/// the difference between its power and toughness" (Doran, Besieged by Time).
#[test]
fn the_difference_between_the_stats_of_a_creature_that_attacks_or_blocks() {
    static BLOCKS: Trigger = Trigger::of(
        TriggerEvent::Blocks { what: None },
        crate::Subject::A(creature_you_control()),
    );
    static EITHER: Trigger = Trigger::of(
        TriggerEvent::Attacks,
        crate::Subject::A(creature_you_control()),
    )
    .also(&BLOCKS);
    const X: &Amount = &Amount::AbsoluteDifference(
        &Amount::Power(Objects::TriggeredOn),
        &Amount::Toughness(Objects::TriggeredOn),
    );
    static ABILITY: Ability = Ability::triggered(&EITHER).effect(&modify(
        Objects::TriggeredOn,
        &[Modification::plus_pt_by(X, X)],
        Duration::EndOfTurn,
    ));
    assert_eq!(
        render_ability(&ABILITY),
        "Whenever a creature you control attacks or blocks, it gets +X/+X until end of turn, where \
         X is the difference between its power and toughness."
    );
}

/// "Up to X target creatures you control get +X/+X until end of turn, where X is the number of
/// colors among permanents you control" (Prismabasher): both numbers are one X, said once.
#[test]
fn one_x_bounds_the_targets_and_sizes_the_bonus() {
    const X: &Amount = &Amount::Distinct(Quality::Color, &permanents(yours()));
    static ABILITY: Ability = Ability::spell()
        .target(&TargetSpec::up_to_amount(
            X,
            TargetKind::Permanent,
            creature_you_control(),
        ))
        .effect(&modify(
            target(),
            &[Modification::plus_pt_by(X, X)],
            Duration::EndOfTurn,
        ));
    assert_eq!(
        render_ability(&ABILITY),
        "Up to X target creatures you control get +X/+X until end of turn, where X is the number \
         of colors among permanents you control."
    );
}

/// "Each other creature you control has hexproof from each of its colors" (Tam, Mindful First-Year).
#[test]
fn hexproof_from_its_own_colors_is_said_of_each_creature() {
    static LAYER: LayerSpec = LayerSpec {
        affected: Objects::Other(&permanents(creature_you_control())),
        condition: None,
        modifications: &[Modification::HexproofFromOwnColors],
    };
    static ABILITY: Ability = Ability::static_ability(&LAYER);
    assert_eq!(
        render_ability(&ABILITY),
        "Each other creature you control has hexproof from each of its colors."
    );
}

/// A cost on a color's creatures, whoever controls them, is each attacker's controller's to
/// pay (Flooded Woodlands), where a cost on this creature alone is yours.
#[test]
fn a_cost_on_every_green_creature_is_paid_by_its_controller() {
    static LAND: CostPart = CostPart::sacrifice(Filter::Types(Types::LAND));
    static GREEN: Filter = Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Colors(Colors::GREEN),
    ]);
    static TOLL: Ability = Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::AttackCostPart {
            creatures: permanents(GREEN),
            cost: &LAND,
        },
        when: When::AsUsual,
    });
    assert_eq!(
        render_ability(&TOLL),
        "Green creatures can't attack unless their controller sacrifices a land of their \
         choice for each green creature they control that's attacking."
    );
}

/// A ban on regenerating that a static ability says of what its own permanent damaged (Bone Shaman).
#[test]
fn what_this_creature_damaged_cant_be_regenerated_this_turn() {
    static BAN: Ability = Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Regenerate(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::DealtDamageByThisThisTurn,
        ]))),
        when: When::Never,
    });
    assert_eq!(
        render_ability(&BAN),
        "Creatures dealt damage by this permanent this turn can't be regenerated this turn."
    );
}
