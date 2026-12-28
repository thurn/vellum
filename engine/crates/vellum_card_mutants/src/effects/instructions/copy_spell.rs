//! Neighbours of an instruction that copies spells or abilities.

use vellum_card::Effect;

use super::super::super::Kind;
use super::super::super::operands::{amounts, objects_of};

/// Another count, other objects to copy, the other choice of new targets and no exception.
pub(super) fn local(effect: Effect, add: &mut impl FnMut(Kind, String, Effect)) {
    let Effect::CopySpell {
        spells,
        count,
        except,
        new_targets,
        controller,
    } = effect
    else {
        return;
    };
    let copy = |count, except, new_targets| Effect::CopySpell {
        spells,
        count,
        except,
        new_targets,
        controller,
    };
    for (name, count) in amounts(count) {
        add(Kind::Amount, name, copy(count, except, new_targets));
    }
    let other = |spells| Effect::CopySpell {
        spells,
        count,
        except,
        new_targets,
        controller,
    };
    objects_of(spells, other, add);
    add(
        Kind::CopyTargets,
        format!("new_targets {}", !new_targets),
        copy(count, except, !new_targets),
    );
    if except.is_some() {
        add(
            Kind::CopyException,
            "except None".to_owned(),
            copy(count, None, new_targets),
        );
    }
}
