//! The kinds of counter a permanent enters with ([`Entry::counters`], [`Entry::additional`]).
//!
//! Implements: none. Keeps the counters that its parent module puts as a permanent arrives.

use vellum_kernel::Number as _;
use vellum_kernel::reference::Permanent;

use super::Entry;
use crate::fixed::Full;
use crate::layout::Layout;

use crate::state::{CounterKind, State};

/// The most kinds of counter besides [`Entry::counters`] a permanent enters with: with it, those
/// an effect gives, its own (loyalty), and one that another permanent's replacement gives.
pub(super) const ADDITIONAL: usize = vellum_card::effect::MOST_ARRIVAL_COUNTERS + 1;

impl<L: Layout> Entry<L> {
    /// Adds `n` counters of `kind` to what the permanent enters with, to those of the same kind
    /// if there are any. [`Full`] for more kinds than there are places.
    pub(crate) fn enters_with(&mut self, kind: CounterKind, n: L::Count) -> Result<(), Full> {
        for place in std::iter::once(&mut self.counters).chain(&mut self.additional) {
            match place {
                Some((k, have)) if *k == kind => {
                    *have = have.checked_add(n).ok_or_else(Full::here)?;
                    return Ok(());
                }
                None => {
                    *place = Some((kind, n));
                    return Ok(());
                }
                Some(_) => {}
            }
        }
        Err(Full::here())
    }
}

/// Puts the counters of [`Entry::additional`] on a permanent that just arrived.
#[cold]
#[inline(never)]
pub(super) fn additional<L: Layout>(
    s: &mut State<L>,
    permanent: Permanent<L>,
    additional: [Option<(CounterKind, L::Count)>; ADDITIONAL],
) -> Result<(), Full> {
    for (kind, amount) in additional.into_iter().flatten() {
        let object = s
            .current(crate::state::ObjectRef::from(permanent))
            .expect("just arrived");
        let _ = s.add_counters(object, kind, amount, false)?;
    }
    Ok(())
}
