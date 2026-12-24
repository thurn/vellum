//! Groups of permanents, who controls them and where they are, as Oracle text words them.

use crate::continuous::{LayerSpec, Modification};
use crate::effect::build::{destroy, target};
use crate::effect::{Amount, Comparison, Condition, Objects, Players};
use crate::ids::Zone;
use crate::render::render_ability;
use crate::{Ability, Colors, Effect, Filter, Subtype, TargetKind, TargetSpec, Types};

const fn all(filter: Filter) -> Objects {
    Objects::All {
        zone: Zone::Battlefield,
        filter,
    }
}

#[test]
fn a_lord_says_its_others_together() {
    static LORD: LayerSpec = LayerSpec {
        affected: Objects::Other(&all(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Colors(Colors::BLACK),
        ]))),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 1)],
    };
    assert_eq!(
        render_ability(&Ability::static_ability(&LORD)),
        "Other black creatures get +1/+1."
    );
}

#[test]
fn a_shared_controller_is_said_once() {
    static SPEC: TargetSpec = TargetSpec::one(
        TargetKind::Permanent,
        Filter::AnyOf(&[
            Filter::All(&[
                Filter::Subtype(Subtype::Island),
                Filter::Whose(&Players::EachOpponent),
            ]),
            Filter::All(&[
                Filter::Subtype(Subtype::Swamp),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ]),
    );
    static DESTROY: Effect = destroy(target());
    assert_eq!(
        render_ability(&Ability::spell().target(&SPEC).effect(&DESTROY)),
        "Destroy target Island or Swamp an opponent controls."
    );
}

#[test]
fn a_count_of_no_ones_permanents_is_on_the_battlefield() {
    static BIRDS: Objects = all(Filter::Subtype(Subtype::Bird));
    static DRAW: Effect = Effect::Draw {
        player: Players::You,
        count: Amount::Count(&BIRDS),
    };
    assert_eq!(
        render_ability(&Ability::spell().effect(&DRAW)),
        "Draw a card for each Bird on the battlefield."
    );
}

#[test]
fn what_you_control_enough_of_starts_with_you() {
    static LANDS: Objects = all(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
        Filter::InZone(Zone::Battlefield),
    ]));
    static BIGGER: LayerSpec = LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&LANDS),
            Comparison::AtLeast,
            Amount::Fixed(8),
        )),
        modifications: &[Modification::ModifyPt(2, 2)],
    };
    assert_eq!(
        render_ability(&Ability::static_ability(&BIGGER)),
        "As long as you control eight or more lands, this permanent gets +2/+2."
    );
}
