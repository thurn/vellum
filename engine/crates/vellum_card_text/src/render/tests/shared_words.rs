//! Words said once for several things: a list's article and noun, what every alternative shares,
//! and the recipients a sentence leaves unsaid.

use super::render_ability;
use crate::continuous::{LayerSpec, Modification};
use crate::effect::build::{destroy, target};
use crate::effect::{Comparison, Objects, Players};
use crate::ids::Zone;
use crate::{Ability, Colors, Filter, Subtype, TargetKind, TargetSpec, Types};

const fn all(filter: Filter) -> Objects {
    Objects::All {
        zone: Zone::Battlefield,
        filter,
    }
}

#[test]
fn creatures_of_one_type_are_named_without_all() {
    static LORD: LayerSpec = LayerSpec {
        affected: all(Filter::All(&[
            Filter::Subtype(Subtype::Goblin),
            Filter::Types(Types::CREATURE),
        ])),
        condition: None,
        modifications: &[Modification::ModifyPt(1, 1)],
    };
    assert_eq!(
        render_ability(&Ability::static_ability(&LORD)),
        "Goblin creatures get +1/+1."
    );
}

#[test]
fn a_color_every_alternative_has_is_said_after_them() {
    const GW: Filter = Filter::Colors(Colors::GREEN.union(Colors::WHITE));
    static SPEC: TargetSpec = TargetSpec::one(
        TargetKind::Permanent,
        Filter::AnyOf(&[
            Filter::All(&[Filter::Types(Types::CREATURE), GW]),
            Filter::All(&[Filter::Types(Types::PLANESWALKER), GW]),
        ]),
    );
    static DESTROY: crate::Effect = destroy(target());
    assert_eq!(
        render_ability(&Ability::spell().target(&SPEC).effect(&DESTROY)),
        "Destroy target creature or planeswalker that's green or white."
    );
}
