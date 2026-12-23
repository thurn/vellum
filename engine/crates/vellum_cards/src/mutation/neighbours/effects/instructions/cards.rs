//! The neighbours of a choice of several objects ([`Effect::ChooseCards`]).

use vellum_card::{Amount, Effect};

use super::super::super::Kind;
use super::super::super::operands::{amounts, objects_in};

/// Another number, another set to choose from, and for "any number of" exactly one or all of them
/// in place of as many as the player likes.
pub(super) fn chosen(effect: Effect, add: &mut impl FnMut(Kind, String, Effect)) {
    let Effect::ChooseCards {
        player,
        among,
        count,
        up_to,
        prompt,
    } = effect
    else {
        unreachable!("only a choice of several objects has these neighbours");
    };
    let build = |among, count, up_to| Effect::ChooseCards {
        player,
        among,
        count,
        up_to,
        prompt,
    };
    if up_to {
        add(
            Kind::Amount,
            "up to one".to_owned(),
            build(among, Amount::Fixed(1), true),
        );
        add(
            Kind::Amount,
            "as many as there are".to_owned(),
            build(among, count, false),
        );
    } else {
        for (name, count) in amounts(count) {
            add(Kind::Amount, name, build(among, count, false));
        }
    }
    for (name, among) in objects_in(among, &|among| build(among, count, up_to)) {
        add(Kind::EffectObjects, name, build(among, count, up_to));
    }
}
