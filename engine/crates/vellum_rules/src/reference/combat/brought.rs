//! Which declarations of attackers obey the most requirements, beside "If this creature attacks, all
//! creatures you control attack if able." ([`vellum_card::Governed::AllAttackIfThisDoes`], see CR
//! 508.1d): the slow answer the attack picks are checked against.
//!
//! The requirement counts in a declaration that has the creature, for each creature in it. Such a
//! declaration is compared with those that have the creature too, since one without it is asked
//! nothing by the ability. And the creature attacks only where the requirements in force without it
//! can still be obeyed as far as they could be.
//!
//! Implements: none. Checks the declaration of attackers (CR 508.1).

/// A declaration that can be paid for.
pub(super) struct Declared {
    /// The creatures added, by their number among those eligible.
    pub mask: u8,
    /// How many requirements it obeys.
    pub obeyed: usize,
    /// How many of them the others must obey too, if they are measured by it: nobody has to pay to
    /// obey one.
    pub asks: Option<usize>,
    /// Whether it sets off just the requirements it was measured with. Another is only what those
    /// are compared with.
    pub as_asked: bool,
}

/// Every declaration that can be paid for.
pub(super) struct Declarations {
    pub payable: Vec<Declared>,
    /// The most requirements one obeys without those that ask nothing of a declaration with no
    /// attacker.
    pub best_without_toll: usize,
    /// The declarations before the first pick, when a pick may have taken a place needed to
    /// reach this set of requirements' maximum.
    pub initial: Option<Vec<Declared>>,
}

impl Declarations {
    /// The most requirements a declaration with all of `with` obeys, if one is measured.
    fn best(&self, with: u8) -> Option<usize> {
        (self.initial.as_ref().unwrap_or(&self.payable).iter())
            .filter(|one| one.mask & with == with)
            .filter_map(|one| one.asks)
            .max()
    }

    /// Whether a declaration with all of `with` obeys `best` requirements.
    fn reaches(&self, with: u8, best: Option<usize>) -> bool {
        (self.payable.iter())
            .any(|one| one.as_asked && one.mask & with == with && Some(one.obeyed) >= best)
    }
}

/// The declarations that are legal. `brings` says how many abilities of each eligible creature have
/// every other one attack with it, and `declared` how many of those declared already do. `with` finds
/// the declarations where that many requirements are on each creature.
pub(super) fn maximal(
    nobody_yet: bool,
    declared: usize,
    brings: &[usize],
    with: &dyn Fn(usize) -> Option<Declarations>,
) -> Option<Vec<u8>> {
    let sources: Vec<u8> = (brings.iter().enumerate())
        .filter(|&(_, &count)| count > 0)
        .map(|(at, _)| 1 << at)
        .collect();
    let all = sources.iter().fold(0, |all, one| all | one);
    let raised = |chosen: u8| {
        let added = (brings.iter().enumerate()).filter(|&(at, _)| chosen & (1 << at) != 0);
        declared + added.map(|(_, count)| count).sum::<usize>()
    };
    let mut legal = Vec::new();
    // Each set of those creatures that may attack together, found by adding one at a time.
    let mut sets = vec![0u8];
    let mut next = 0;
    while let Some(&chosen) = sets.get(next) {
        next += 1;
        let found = with(raised(chosen))?;
        let best = found.best(chosen);
        legal.extend(
            (found.payable.iter())
                .filter(|one| one.as_asked && one.mask & all == chosen)
                .filter(|one| {
                    let nobody_attacks = one.mask == 0 && nobody_yet;
                    Some(one.obeyed) >= best || (nobody_attacks && found.best_without_toll == 0)
                })
                .map(|one| one.mask),
        );
        for &one in &sources {
            let more = chosen | one;
            if !sets.contains(&more) && found.reaches(more, best) {
                sets.push(more);
            }
        }
    }
    Some(legal)
}
