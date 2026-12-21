//! Neighbours of library and outside-the-game search instructions.

use vellum_card::{Effect, Filter};

use super::super::super::Kind;
use super::super::super::operands::amounts;
use super::super::super::targets::{Scope, filters_matching};
use super::super::accepted;

pub(super) fn neighbours(effect: Effect, add: &mut impl FnMut(Kind, String, Effect)) {
    match effect {
        Effect::Wish { filter } => {
            let mut saw_any = false;
            for (name, changed) in filters_matching(filter, Scope::Card, &|f| {
                accepted(vellum_card::prelude::wish(f))
            }) {
                saw_any |= changed == Filter::Any;
                add(
                    Kind::SearchFilter,
                    name,
                    vellum_card::prelude::wish(changed),
                );
            }
            if filter != Filter::Any && !saw_any {
                add(
                    Kind::SearchFilter,
                    "filter Filter::Any".to_owned(),
                    vellum_card::prelude::wish(Filter::Any),
                );
            }
        }
        Effect::Search {
            player,
            filter,
            count,
            found,
        } => {
            let with = |filter, count| Effect::Search {
                player,
                filter,
                count,
                found,
            };
            let mut saw_any = false;
            for (name, changed) in
                filters_matching(filter, Scope::Card, &|f| accepted(with(f, count)))
            {
                saw_any |= changed == Filter::Any;
                add(Kind::SearchFilter, name, with(changed, count));
            }
            if filter != Filter::Any && !saw_any {
                add(
                    Kind::SearchFilter,
                    "filter Filter::Any".to_owned(),
                    with(Filter::Any, count),
                );
            }
            for (name, count) in amounts(count) {
                add(Kind::Amount, name, with(filter, count));
            }
        }
        Effect::SearchZones {
            searcher,
            owner,
            zones,
            filter,
            count,
            found,
        } => {
            let with = |filter, count| Effect::SearchZones {
                searcher,
                owner,
                zones,
                filter,
                count,
                found,
            };
            let mut saw_any = false;
            for (name, changed) in
                filters_matching(filter, Scope::Card, &|f| accepted(with(f, count)))
            {
                saw_any |= changed == Filter::Any;
                add(Kind::SearchFilter, name, with(changed, count));
            }
            if filter != Filter::Any && !saw_any {
                add(
                    Kind::SearchFilter,
                    "filter Filter::Any".to_owned(),
                    with(Filter::Any, count),
                );
            }
            for (name, count) in amounts(count) {
                add(Kind::Amount, name, with(filter, count));
            }
        }
        _ => unreachable!("only search instructions"),
    }
}
