//! What an instruction or an Aura does to a creature, where a condition, a duration or a
//! missing color changes the sentence.

use crate::continuous::{Duration, Modification, PtSigns};
use crate::effect::{Comparison, Condition, Objects, Span, Tally};
use crate::filter::{Filter, Stat, StatValue};
use crate::prelude::{
    Ability, Amount, Effect, Keywords, LayerSpec, TargetSpec, if_then, modify, sequence, target,
};
use crate::render::render_ability;
use crate::{Players, SpecIx, Subtype, Types};

const fn power_is(cmp: Comparison) -> Condition {
    Condition::Is(
        Objects::Target(SpecIx::new(0)),
        Filter::stat(Stat::Power, cmp, StatValue::Number(2)),
    )
}

/// Savage Swipe: "Target creature you control gets +2/+2 until end of turn if its power is 2."
/// A floor on the power is said first.
#[test]
fn an_exact_power_is_asked_after_the_bonus() {
    static BONUS: Effect = modify(
        target(),
        &[Modification::ModifyPt(2, 2)],
        Duration::EndOfTurn,
    );
    static SPELL: TargetSpec = TargetSpec::creature();
    static EXACT: Effect = if_then(power_is(Comparison::Equal), &BONUS);
    static AT_LEAST: Effect = if_then(power_is(Comparison::AtLeast), &BONUS);
    let render = |effect| render_ability(&Ability::spell().target(&SPELL).effect(effect));
    assert_eq!(
        render(&EXACT),
        "Target creature gets +2/+2 until end of turn if its power is 2."
    );
    assert!(render(&AT_LEAST).starts_with("If "));
}

/// Fists of Flame: the duration leads a bonus counted "for each", which it would otherwise
/// seem to belong to. A bonus said with "where X" keeps the duration after it.
#[test]
fn a_duration_leads_keywords_and_a_bonus_for_each_card_drawn() {
    const DRAWN: Amount = Amount::Tally(Players::You, Tally::CardsDrawn, Span::ThisTurn);
    static SPELL: TargetSpec = TargetSpec::creature();
    static POWER: Effect = sequence(&[modify(
        target(),
        &[
            Modification::AddKeywords(Keywords::TRAMPLE),
            Modification::pt_by(&DRAWN, &Amount::Fixed(0), PtSigns::Plus),
        ],
        Duration::EndOfTurn,
    )]);
    static BOTH: Effect = sequence(&[modify(
        target(),
        &[
            Modification::AddKeywords(Keywords::TRAMPLE),
            Modification::pt_by(&DRAWN, &DRAWN, PtSigns::Plus),
        ],
        Duration::EndOfTurn,
    )]);
    let render = |effect| render_ability(&Ability::spell().target(&SPELL).effect(effect));
    assert_eq!(
        render(&POWER),
        "Until end of turn, target creature gains trample and gets +1/+0 for each card you've \
         drawn this turn."
    );
    assert!(render(&BOTH).starts_with("Target creature gains trample"));
}

/// Reprobation: "Enchanted creature loses all abilities and is a Coward creature with base
/// power and toughness 0/1." With no card type set, the sentence is not this one.
#[test]
fn an_aura_that_sets_no_color_names_the_new_type() {
    static BECOMES: LayerSpec = LayerSpec {
        affected: Objects::AttachedTo,
        condition: None,
        modifications: &[
            Modification::LoseAllAbilities,
            Modification::SetTypes(Types::CREATURE),
            Modification::SetBasePt(&Amount::Fixed(0), &Amount::Fixed(1)),
            Modification::SetSubtype(Subtype::Coward),
        ],
    };
    static NO_TYPES: LayerSpec = LayerSpec {
        affected: Objects::AttachedTo,
        condition: None,
        modifications: &[
            Modification::LoseAllAbilities,
            Modification::SetBasePt(&Amount::Fixed(0), &Amount::Fixed(1)),
            Modification::SetSubtype(Subtype::Coward),
        ],
    };
    let render = |layer| render_ability(&Ability::static_ability(layer));
    assert!(render(&BECOMES).ends_with(
        "loses all abilities and is a Coward creature with base power and toughness 0/1."
    ));
    assert!(!render(&NO_TYPES).contains("is a Coward creature"));
}
