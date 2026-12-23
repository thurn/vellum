//! Neighbours of a look at the top of a library ([`Effect::Dig`]).

use vellum_card::{Choose, Effect, Taken};

use super::super::super::operands::{conditions_matching, recipients};
use super::super::super::targets::{Scope, filters_matching};
use super::super::super::{costs, leak};
use super::super::accepted;
use super::{Kind, player_count};

/// Changes what is taken, by its filter, its condition or how many cards are exiled face down;
/// whose library it is, where that is not the looker's; and who looks at how many cards.
pub(super) fn neighbours(effect: &Effect, add: &mut impl FnMut(Kind, String, Effect)) {
    let Effect::Dig {
        player,
        library,
        look,
        take,
        top,
        top_optional,
        rest,
    } = *effect
    else {
        return;
    };
    let dig = |player, library, look, take| Effect::Dig {
        player,
        library,
        look,
        take,
        top,
        top_optional,
        rest,
    };
    let with_take = |take| dig(player, library, look, take);
    match take {
        Taken::PutIf {
            base,
            condition,
            instead,
        } => {
            let build = |c| {
                with_take(Taken::PutIf {
                    base,
                    condition: leak(c),
                    instead,
                })
            };
            for (name, changed) in conditions_matching(*condition, &|c| accepted(build(c))) {
                add(Kind::EffectCondition, name, build(changed));
            }
        }
        Taken::Choose(choose) => {
            let build = |filter| with_take(Taken::Choose(leak(Choose { filter, ..*choose })));
            let found = filters_matching(choose.filter, Scope::Card, &|f| accepted(build(f)));
            for (name, changed) in found {
                add(Kind::SearchFilter, name, build(changed));
            }
        }
        // The second pick by its filter, and each pick left out.
        Taken::ChooseThen(first, then) => {
            let build =
                |filter| with_take(Taken::ChooseThen(first, leak(Choose { filter, ..*then })));
            for (name, changed) in
                filters_matching(then.filter, Scope::Card, &|f| accepted(build(f)))
            {
                add(Kind::SearchFilter, name, build(changed));
            }
            for (name, only) in [
                ("the second pick alone", then),
                ("the first pick alone", first),
            ] {
                add(
                    Kind::SequenceStep,
                    name.to_owned(),
                    with_take(Taken::Choose(only)),
                );
            }
        }
        Taken::MayTakeRevealed(filter) => {
            let build = |filter| with_take(Taken::MayTakeRevealed(filter));
            for (name, changed) in filters_matching(filter, Scope::Card, &|f| accepted(build(f))) {
                add(Kind::SearchFilter, name, build(changed));
            }
        }
        // Hideaway's one card is its keyword's, and every other count is the card's.
        Taken::FaceDown(n) if library.is_some() => {
            for n in costs::unsigned(n).filter(|&n| n >= 1) {
                let exiles = with_take(Taken::FaceDown(n));
                add(Kind::Amount, format!("exiling {n}"), exiles);
            }
        }
        Taken::None | Taken::FaceDown(_) | Taken::OneOfEachType | Taken::Alternate { .. } => {}
    }
    if let Some(&whose) = library {
        for (name, whose) in recipients(whose) {
            let other = dig(player, Some(leak(whose)), look, take);
            add(Kind::EffectPlayers, format!("library of {name}"), other);
        }
        // The looker's own library instead.
        add(
            Kind::EffectPlayers,
            "their own library".to_owned(),
            dig(player, None, look, take),
        );
    }
    player_count(
        player,
        look,
        |player, look| dig(player, library, look, take),
        add,
    );
}
