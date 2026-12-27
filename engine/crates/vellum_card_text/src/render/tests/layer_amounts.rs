//! The amounts and conditions that static abilities read as their layer applies.

use crate::continuous::{LayerSpec, Modification};
use crate::effect::build::{creature, exists, land, permanents, yours};
use crate::phrases::power_is;
use crate::prelude::{
    Ability, Amount, Comparison, Condition, CounterKind, Objects, Players, Quality, Span, Subtype,
    Tally, Zone,
};
use crate::render::render_ability;
use crate::{Filter, Keywords};

const fn this(condition: Option<Condition>, modifications: &'static [Modification]) -> LayerSpec {
    LayerSpec {
        affected: Objects::This,
        condition,
        modifications,
    }
}

#[test]
fn amounts_that_the_layers_read_render_as_oracle_text() {
    const TYPES: Amount = Amount::AtMost(10, &Amount::CreatureTypesOf(Objects::Those));
    static EACH: LayerSpec = LayerSpec {
        affected: permanents(Filter::All(&[creature(), yours()])),
        condition: None,
        modifications: &[Modification::plus_pt_by(&TYPES, &TYPES)],
    };
    static COLORS: LayerSpec = this(
        None,
        &[Modification::plus_pt_by(
            &Amount::Distinct(
                Quality::Color,
                &permanents(Filter::All(&[Filter::Subtype(Subtype::Ally), yours()])),
            ),
            &Amount::Fixed(0),
        )],
    );
    static COUNTERS: LayerSpec = this(
        None,
        &[power_is(&Amount::Counters(
            permanents(Filter::All(&[land(), yours()])),
            CounterKind::PlusOne,
        ))],
    );
    const ON_OTHERS: Amount = Amount::Counters(
        Objects::ExceptThose(&permanents(Filter::All(&[creature(), yours()]))),
        CounterKind::PlusOne,
    );
    static OTHERS: LayerSpec = this(None, &[Modification::plus_pt_by(&ON_OTHERS, &ON_OTHERS)]);
    let render = |spec| render_ability(&Ability::static_ability(spec));
    assert_eq!(
        render(&OTHERS),
        "This permanent gets +1/+1 for each +1/+1 counter on other creatures you control."
    );
    assert_eq!(
        render(&EACH),
        "Each creature you control gets +1/+1 for each of its creature types, to a maximum of 10."
    );
    assert_eq!(
        render(&COLORS),
        "This permanent gets +1/+0 for each color among Allies you control."
    );
    assert_eq!(
        render(&COUNTERS),
        "This permanent's power is equal to the number of +1/+1 counters on lands you control."
    );
}

#[test]
fn a_lesson_in_the_graveyard_and_a_land_entering_render_as_oracle_text() {
    static LESSON: LayerSpec = this(
        Some(Condition::Compare(
            Amount::Count(&Objects::InZoneOf {
                zone: Zone::Graveyard,
                players: &Players::You,
                filter: Filter::Subtype(Subtype::Lesson),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        &[Modification::ModifyPt(1, 1)],
    );
    static LAND: LayerSpec = this(
        Some(Condition::Any(&[
            exists(&permanents(Filter::All(&[creature(), land(), yours()]))),
            Condition::Compare(
                Amount::Tally(Players::You, Tally::LandsEntered, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
        ])),
        &[
            Modification::ModifyPt(1, 0),
            Modification::AddKeywords(Keywords::TRAMPLE),
        ],
    );
    let render = |spec| render_ability(&Ability::static_ability(spec));
    assert_eq!(
        render(&LESSON),
        "This permanent gets +1/+1 as long as there's a Lesson card in your graveyard."
    );
    assert_eq!(
        render(&LAND),
        "As long as you control a land creature or a land entered the battlefield under your \
         control this turn, this permanent gets +1/+0 and has trample."
    );
}
