//! Amounts an ability calls X, and small clauses, in Oracle wording.

use crate::SpecIx;
use crate::prelude::{
    Ability, Amount, Effect, Filter, LayerSpec, Modification, Objects, Players, Recipients,
    RuleChange, SpellCost, Subtype, TargetSpec, Trigger, Types, Zone, sacrifice, this,
};
use crate::render::render_ability;

static CREATURES: Amount = Amount::Count(&Objects::All {
    zone: Zone::Battlefield,
    filter: Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
});

/// Essence Harvest says what X is once, after both instructions that read it.
#[test]
fn an_ability_that_calls_its_amount_x_says_what_x_is() {
    static HARVEST: Effect = Effect::Sequence(&[
        Effect::LoseLife {
            player: Players::You,
            amount: CREATURES,
        },
        Effect::GainLife {
            player: Players::You,
            amount: CREATURES,
        },
    ]);
    assert_eq!(
        render_ability(&Ability::spell().where_x().effect(&HARVEST)),
        "You lose X life and you gain X life, where X is the number of creatures you control."
    );
}

/// Akiri, Line-Slinger counts "for each" where power alone rises, unless the card calls it X.
#[test]
fn one_rising_side_counts_for_each() {
    static SLINGER: LayerSpec = LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::plus_pt_by(&CREATURES, &Amount::Fixed(0))],
    };
    assert_eq!(
        render_ability(&Ability::static_ability(&SLINGER)),
        "This permanent gets +1/+0 for each creature you control."
    );
    assert_eq!(
        render_ability(&Ability::static_ability(&SLINGER).where_x()),
        "This permanent gets +X/+0, where X is the number of creatures you control."
    );
}

/// Seismic Strike's text names what is dealt damage before "equal to".
#[test]
fn counted_damage_names_its_recipient_first() {
    static STRIKE: Effect = Effect::DealDamage {
        to: Recipients::Permanents(Objects::Target(SpecIx::new(0))),
        amount: CREATURES,
    };
    static TARGETS: [TargetSpec; 1] = [TargetSpec::creature()];
    let spell = Ability::spell()
        .recipient_first()
        .targeting(&TARGETS)
        .effect(&STRIKE);
    assert_eq!(
        render_ability(&spell),
        "This spell deals damage to target creature equal to the number of creatures you control."
    );
}

/// Ballyrush Banneret names both kinds of spell with "and".
#[test]
fn two_kinds_of_spell_are_joined_with_and() {
    static BANNERET: RuleChange = RuleChange::spell_costs(
        Players::You,
        Filter::AnyOf(&[
            Filter::Subtype(Subtype::Kithkin),
            Filter::Subtype(Subtype::Soldier),
        ]),
        SpellCost::Less(1),
    );
    assert_eq!(
        render_ability(&Ability::rule_change(&BANNERET)),
        "Kithkin spells and Soldier spells you cast cost {1} less to cast."
    );
}

/// Jackalope Herd returns itself, so its trigger happens once.
#[test]
fn an_ability_that_removes_its_source_says_when() {
    static TRIGGER: Trigger = Trigger::casts(Players::You, Filter::Any);
    static LEAVE: Effect = sacrifice(this());
    assert_eq!(
        render_ability(&Ability::triggered(&TRIGGER).effect(&LEAVE)),
        "When you cast a spell, sacrifice this permanent."
    );
}

/// Undercity Upheaval and Lukka, Bound to Ruin divide a total counted as the division is announced,
/// and say so. A triggered ability, like Ureni's, does not.
#[test]
fn a_counted_total_is_read_as_the_division_is_announced() {
    static COUNTERS: Effect = Effect::AddCounters {
        objects: Objects::Target(SpecIx::new(0)),
        kind: crate::CounterKind::PlusOne,
        count: Amount::Divided {
            spec: SpecIx::new(0),
            total: crate::DividedTotal::Of(&CREATURES),
        },
    };
    static TARGETS: TargetSpec = TargetSpec::creature().range(0, u8::MAX);
    let said = "istribute X +1/+1 counters among any number of target creatures, where X is the \
                number of creatures you control";
    for (ability, text) in [
        (Ability::spell(), format!("D{said} as you cast this spell.")),
        (
            Ability::activated(crate::Cost::TAP),
            format!("{{T}}: D{said} as you activate this ability."),
        ),
        (
            Ability::triggered(&Trigger::ENTERS),
            format!("When this permanent enters, d{said}."),
        ),
    ] {
        assert_eq!(
            render_ability(&ability.target(&TARGETS).effect(&COUNTERS)),
            text
        );
    }
}
