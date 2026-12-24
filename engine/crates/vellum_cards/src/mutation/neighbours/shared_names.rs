//! Neighbours of "the same name as another [permanent]" ([`Filter::SharesNameWithAnother`]): the
//! permanents it compares with are others, or the name is not shared.

use vellum_card::Filter;

use super::targets::{Scope, filters_matching};
use super::{Neighbours, leak};

pub(super) fn parts(
    other: &'static Filter,
    rebuild: &dyn Fn(Filter) -> Filter,
    valid: &dyn Fn(Filter) -> bool,
) -> Neighbours<Filter> {
    let wrap = |other| Filter::SharesNameWithAnother(leak(other));
    let compared = filters_matching(*other, Scope::Battlefield, &|f| valid(rebuild(wrap(f))));
    let mut out: Neighbours<Filter> = compared
        .into_iter()
        .map(|(name, f)| (format!("name shared with {name}"), wrap(f)))
        .collect();
    let unshared = Filter::Not(leak(Filter::SharesNameWithAnother(other)));
    if valid(rebuild(unshared)) {
        out.push(("name not shared".to_owned(), unshared));
    }
    out
}
