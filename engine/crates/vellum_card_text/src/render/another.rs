//! "Another" in the words for what a replacement's source may be.

use crate::effect::Objects;
use crate::filter::Filter;

/// `said`, a source `filter` describes, with "another" where the filter leaves out the
/// permanent with the ability: "another red source you control".
pub(super) fn another(filter: Filter, said: String) -> String {
    let leaves_this_out = matches!(filter, Filter::All(parts)
        if parts.contains(&Filter::Not(&Filter::OneOf(&Objects::This))));
    if leaves_this_out
        && let Some((source, _)) = said.split_once(" other than ")
        && let Some(noun) = source
            .strip_prefix("a ")
            .or_else(|| source.strip_prefix("an "))
    {
        return format!("another {noun}");
    }
    said
}
