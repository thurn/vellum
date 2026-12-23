//! Very large changes, doubling and tripling, sums, an ability's own permanent beside a group,
//! and the line about how many copies a deck may hold.

use crate::continuous::{Duration, LayerSpec, Modification};
use crate::effect::build::{creature, modify, permanents, target, yours};
use crate::prelude::{Ability, Amount, Condition, Objects, Players, Subtype, TargetSpec};
use crate::render::render_ability;
use crate::{Filter, Keywords};

#[test]
fn large_and_multiplied_changes_render_as_oracle_text() {
    const fn spell(modifications: &'static [Modification]) -> crate::Effect {
        modify(target(), modifications, Duration::EndOfTurn)
    }
    const fn times(factor: u8, power: bool, toughness: bool) -> Modification {
        Modification::MultiplyPt {
            factor,
            power,
            toughness,
        }
    }
    static LOWERED: crate::Effect = spell(&[Modification::ModifyPtLarge(0, -9999)]);
    static DOUBLED: crate::Effect = spell(&[times(2, true, true)]);
    static TRIPLED: crate::Effect = spell(&[times(3, true, false)]);
    let render = |effect| {
        render_ability(
            &Ability::spell()
                .target(&const { TargetSpec::creature() })
                .effect(effect),
        )
    };
    assert_eq!(
        render(&LOWERED),
        "Target creature gets -0/-9999 until end of turn."
    );
    assert_eq!(
        render(&DOUBLED),
        "Double target creature's power and toughness until end of turn."
    );
    assert_eq!(
        render(&TRIPLED),
        "Triple the power of target creature until end of turn."
    );
}

#[test]
fn a_sum_and_a_group_with_this_render_as_oracle_text() {
    const ALLIES: Amount = Amount::Count(&permanents(Filter::All(&[
        Filter::Subtype(Subtype::Ally),
        yours(),
    ])));
    const CREATURES: Amount = Amount::Count(&permanents(Filter::All(&[creature(), yours()])));
    static SUM: LayerSpec = LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[Modification::plus_pt_by(
            &Amount::Sum(&ALLIES, &CREATURES),
            &Amount::Sum(&ALLIES, &CREATURES),
        )],
    };
    static GROUP: LayerSpec = LayerSpec {
        affected: permanents(Filter::AnyOf(&[
            Filter::OneOf(&Objects::This),
            Filter::All(&[Filter::Subtype(Subtype::Ally), yours()]),
        ])),
        condition: Some(Condition::TurnOf(Players::You)),
        modifications: &[Modification::AddKeywords(Keywords::FLYING)],
    };
    let render = |spec| render_ability(&Ability::static_ability(spec));
    assert_eq!(
        render(&SUM),
        "This permanent gets +1/+1 for each Ally you control and each creature you control."
    );
    assert_eq!(
        render(&GROUP),
        "During your turn, this permanent and Allies you control have flying."
    );
}
