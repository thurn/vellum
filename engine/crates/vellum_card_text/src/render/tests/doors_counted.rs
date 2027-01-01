//! What counts the unlocked doors of Rooms, and the names among them.

use crate::Filter;
use crate::continuous::{LayerSpec, Modification};
use crate::effect::Found;
use crate::effect::build::{if_then, permanents, search, you, yours};
use crate::prelude::{
    Ability, Amount, Comparison, Condition, Effect, Objects, Players, Quality, Subtype,
};
use crate::render::render_ability;
use vellum_card::TurnEffect;

const ROOMS: Objects = permanents(Filter::All(&[Filter::Subtype(Subtype::Room), yours()]));

#[test]
fn a_condition_on_unlocked_doors_renders_as_oracle_text() {
    static BONUS: LayerSpec = LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::UnlockedDoors(&ROOMS),
            Comparison::AtLeast,
            Amount::Fixed(2),
        )),
        modifications: &[Modification::ModifyPt(3, 0)],
    };
    let rendered = render_ability(&Ability::static_ability(&BONUS));
    assert!(
        rendered.contains("there are two or more unlocked doors among Rooms you control"),
        "{rendered}"
    );
}

#[test]
fn a_number_of_unlocked_doors_renders_as_oracle_text() {
    const LOSE: Effect = Effect::LoseLife {
        player: Players::You,
        amount: Amount::UnlockedDoors(&ROOMS),
    };
    let rendered = render_ability(&Ability::spell().effect(&LOSE));
    assert!(
        rendered.contains("the number of unlocked doors among Rooms you control"),
        "{rendered}"
    );
}

#[test]
fn different_names_of_rooms_are_among_their_unlocked_doors() {
    const WIN: Effect = if_then(
        Condition::Compare(
            Amount::Distinct(Quality::Name, &ROOMS),
            Comparison::AtLeast,
            Amount::Fixed(8),
        ),
        &Effect::Turn(TurnEffect::WinGame(Players::You)),
    );
    let rendered = render_ability(&Ability::spell().effect(&WIN));
    assert!(
        rendered.contains(
            "there are eight or more different names among unlocked doors of Rooms you control"
        ),
        "{rendered}"
    );
}

#[test]
fn a_search_for_another_name_renders_as_oracle_text() {
    const FIND: Effect = search(
        you(),
        Filter::All(&[
            Filter::Subtype(Subtype::Room),
            Filter::Not(&Filter::SameNameAs(&ROOMS)),
        ]),
        Found::RevealToHand,
    );
    let rendered = render_ability(&Ability::spell().effect(&FIND));
    assert!(
        rendered.contains("a Room card that doesn't have the same name as a Room you control"),
        "{rendered}"
    );
}
