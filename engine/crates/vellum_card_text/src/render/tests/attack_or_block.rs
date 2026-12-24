//! "Can't attack or block" as Pacifism and Blind-Spot Giant say it: of the creature an Aura
//! enchants, and of the creature itself with the condition that lifts the ban after "unless".

use super::{one_face, render};
use crate::prelude::{
    Ability, Amount, CardDef, Comparison, Condition, Face, Filter, Governed, Objects, Players,
    RuleChange, Subtype, Subtypes, TargetSpec, Types, When, Zone,
};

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
