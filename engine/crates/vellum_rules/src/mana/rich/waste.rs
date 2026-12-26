//! Which sets of sources only wasteful payments tap, remembered across one search for plans.
//!
//! Implements: none. Cuts the walks of `mana::rich::plans` short.

use std::cell::{OnceCell, RefCell};
use std::collections::BTreeMap;

use crate::card::ManaCost;
use crate::layout::{Layout, Table};

use super::super::solver::{MOST_PLANS_WEIGHED, RememberedSet};
use super::super::sources::Sources;
use super::super::{KINDS, Taps};
use super::extra::Priced;
use super::prune::is_wasteful;

/// The sources that a payment could do without some of, as the waste tests read them. A payment
/// that exerts nothing is judged beside what the sources make without being exerted: a creature
/// that makes one mana for {T}, or two for {T} and exerting it, pays {2} alone, but a payment that
/// taps a land with it instead wastes nothing, since the creature then untaps as usual (see
/// CR 701.43a).
pub(super) struct Judged<'a, L: Layout> {
    all: &'a Sources<L>,
    /// The sources without the activations that exert, once asked for: `None` where there are none.
    unexerted: OnceCell<Option<Sources<L>>>,
}

impl<'a, L: Layout> Judged<'a, L> {
    pub(super) fn new(all: &'a Sources<L>) -> Self {
        Self {
            all,
            unexerted: OnceCell::new(),
        }
    }

    /// Every source, with every activation.
    pub(super) fn all(&self) -> &'a Sources<L> {
        self.all
    }

    /// The sources that a payment is judged beside, which `exerts` a permanent or none.
    pub(super) fn beside(&self, exerts: bool) -> &Sources<L> {
        if exerts {
            return self.all;
        }
        let unexerted = self.unexerted.get_or_init(|| {
            super::may_exert(&self.all.extras).then(|| {
                let mut sources = self.all.clone();
                for extra in &mut sources.extras {
                    extra.keep_activations(|act| !act.exerts);
                }
                sources
            })
        });
        unexerted.as_ref().unwrap_or(self.all)
    }
}

/// Whether a payment that taps each set of sources the search has met is wasteful
/// ([`is_wasteful`]). That depends on the sources alone, not on what they make, and a source
/// that makes several mana in any combination of colors has an option for each combination: with
/// "{5}, {T}: Add five mana in any combination of colors.", up to 126. The search walks the
/// other sources again for each of them, and would weigh the same wasteful sets every time.
///
/// More sources never make a payment less wasteful, so a [`super::walk::Walk`] adds nothing to a
/// set that is wasteful.
pub(super) struct Wastes<'a, L: Layout> {
    pool: [L::Mana; KINDS],
    cost: ManaCost<u64, u64>,
    sources: &'a Sources<L>,
    /// The answers, by the remembered mana and how many of each class and extra, eight to a word.
    asked: RefCell<BTreeMap<Vec<u64>, bool>>,
    /// The key being looked up, kept to reuse its allocation.
    key: RefCell<Vec<u64>>,
}

impl<'a, L: Layout> Wastes<'a, L> {
    /// `None` where the search does without: where no source has more `options` than one for each
    /// kind of mana, so few walks meet the same set, and where whether a payment is wasteful
    /// depends on more than its sources, as [`super::prune::is_wasteful_plan`] says, or is read
    /// from the board as each source is activated (`recounts`).
    pub(super) fn of(
        pool: [L::Mana; KINDS],
        cost: ManaCost<u64, u64>,
        sources: &'a Sources<L>,
        options: &[Priced<L::Mana>],
        recounts: bool,
    ) -> Option<Self> {
        // The options of one source are next to each other.
        let several = options
            .windows(KINDS + 1)
            .any(|w| w[0].extra == w[KINDS].extra);
        let by_sources = || {
            (sources.extras.iter())
                .flat_map(|extra| &extra.activations)
                .all(|act| act.removes.is_none() && !act.exerts)
        };
        (several && !recounts && by_sources()).then(|| Self {
            pool,
            cost,
            sources,
            asked: RefCell::default(),
            key: RefCell::default(),
        })
    }

    /// Whether every payment that taps `taps` of the classes and `extra_used` of the extras and
    /// spends `rem_used` of the remembered mana, whatever else it taps, is wasteful.
    /// `false` also where the search has asked about [`MOST_PLANS_WEIGHED`] sets already, or
    /// the layout is too small to say.
    pub(super) fn all_wasteful(
        &self,
        taps: &Taps<L>,
        extra_used: &Taps<L>,
        rem_used: RememberedSet,
    ) -> bool {
        if let Some(wasteful) = self.known(taps, extra_used, rem_used) {
            return wasteful;
        }
        if self.asked.borrow().len() >= MOST_PLANS_WEIGHED as usize {
            return false;
        }
        let Ok(wasteful) = is_wasteful(
            self.pool,
            self.sources,
            taps,
            extra_used,
            rem_used,
            self.cost,
        ) else {
            return false;
        };
        self.asked
            .borrow_mut()
            .insert(self.key.borrow().clone(), wasteful);
        wasteful
    }

    /// Whether the payment that taps exactly these sources is wasteful, if the search has asked.
    pub(super) fn known(
        &self,
        taps: &Taps<L>,
        extra_used: &Taps<L>,
        rem_used: RememberedSet,
    ) -> Option<bool> {
        let mut key = self.key.borrow_mut();
        key.clear();
        key.push(u64::from(rem_used));
        let classes = &taps.as_slice()[..self.sources.classes().len()];
        let extras = &extra_used.as_slice()[..self.sources.extras.len()];
        for eight in classes.chunks(8).chain(extras.chunks(8)) {
            key.push(eight.iter().fold(0, |word, &n| word << 8 | u64::from(n)));
        }
        self.asked.borrow().get(key.as_slice()).copied()
    }
}
