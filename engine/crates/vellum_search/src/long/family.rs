//! The searcher's settings: the axes of a [`Family`], its name in the ladder's notation,
//! and the [`Options`] that refine it.

use crate::Sight;
use crate::rollout::{RolloutPolicy, Rules};
use crate::values::Knowledge;
use std::fmt;
use std::hash::Hash;
use std::str::FromStr;
use vellum_engine::GameTable;

/// How the search treats what it cannot see.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Method {
    /// A tree per world, each world sampled once.
    Pimc { worlds: u16 },
    /// Bounded turn search on own-turn empty-stack priority, PIMC elsewhere.
    Turn,
    /// Turn search that uses the work budget for more scoring worlds.
    TurnBudget,
    /// `trees` root-parallel trees, a fresh world each iteration.
    Ismcts { trees: u16 },
}

/// How a new node is scored.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Leaf {
    /// A softmax rollout to the end of the game.
    Rollout,
    /// A softmax rollout to the first decision `turns` turns on, then the evaluation.
    Cutoff { turns: u8 },
    /// The evaluation of the position.
    Eval,
}

/// A searcher's settings, its budget aside: what a family of entrants shares.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Family {
    pub method: Method,
    pub sight: Sight,
    pub leaf: Leaf,
    pub knowledge: Knowledge,
    pub options: Options,
}

impl Family {
    /// The policy that plays and scores everything inside this family's simulated games:
    /// tree expansion and its ordering, rollouts, the paired test's playouts and the turn
    /// search's proposals, continuations and rewards. Fitted values with
    /// [`Options::fitroll`].
    pub fn rollout_policy(self, t: &GameTable) -> RolloutPolicy {
        let knowledge = if self.options.fitroll {
            Knowledge::Fitted
        } else {
            self.knowledge
        };
        RolloutPolicy::with_rules(t, knowledge, self.options.rules())
    }

    /// The policy that answers at the real decision only: the default move, the [`guarded`]
    /// test, the [`Options::sure`] answers and the combat planner's values at the root.
    /// Fitted values with [`Options::fitroot`]. The same as [`Family::rollout_policy`]
    /// unless one of those two options is set.
    pub fn root_policy(self, t: &GameTable) -> RolloutPolicy {
        let knowledge = if self.options.fitroot {
            Knowledge::Fitted
        } else {
            self.knowledge
        };
        RolloutPolicy::with_rules(t, knowledge, self.options.rules())
    }
}

/// What a family adds to the plain search, each switchable on its own. None by
/// default: a family named without them plays as it always has.
// Independent switches by design, one a part of the family's name, each set or not by a rung.
#[allow(clippy::struct_excessive_bools)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Options {
    /// Where [`guarded`], the root defaults to greedy's answer (or the expert's with
    /// [`Options::expert`]). The search's own choice
    /// replaces it only by a clear lead ([`ANCHOR_MARGIN`], [`ANCHOR_ERRORS`]), measured tree
    /// by tree after the last quarter of the work goes to the two alone. Most of a search's
    /// choices lead the runner-up by less than noise; there, a sensible default beats a coin
    /// flip.
    pub anchor: bool,
    /// With [`Options::anchor`], use the live expert's answer as the default at every
    /// searched decision. A yardstick for how much a good default is worth, never a champion.
    pub expert: bool,
    /// With [`Options::anchor`], [`guarded`] holds greedy's answer at attacker declarations,
    /// choices of up to a number of objects, and picks from the player's hand other than
    /// mulligan bottoms. At priority it holds against casts and activations scored at 0 or less.
    pub guard: bool,
    /// Below the root, greedy answers the questions asked while casting or resolving
    /// ([`answered_by_policy`]), so an option followed by a wide choice is not valued as if
    /// that choice were made at random.
    pub mid: bool,
    /// At the root, the candidate with the best tree-averaged mean replaces the one visited
    /// most where it clearly leads ([`by_means`]). The vote lets visits overrule the means:
    /// Jace, Wielder led an attack by 0.015 and lost on visits
    /// (`docs/incidents/2026-11-07-snapcaster-and-jace-wielder.md`).
    pub means: bool,
    /// Hold instant-speed plays until a useful window.
    pub hold: bool,
    /// Avoid spending resources on effects with no worthwhile targets.
    pub waste: bool,
    /// With the anchor, use the combat planner's answer at declarations and their targets.
    /// Below the root, the planner answers those decisions for both players on the root's turn.
    pub combat: bool,
    /// Try unvisited children in descending order of their greedy scores, including at the root.
    pub order: bool,
    /// With the anchor, let the rollout policy answer choices of up to a number of
    /// objects and offers to search a library without planting a tree. With
    /// `goals`, also let it keep opening hands and choose mulligan bottoms
    /// when a win depends on the size of the player's library.
    pub sure: bool,
    /// Check a tree's guarded challenger against the default in fresh worlds with paired rollouts.
    pub paired: bool,
    /// Hold the default at every searched decision. Requires paired rollouts.
    pub first: bool,
    /// Value near-term alternate wins when scoring simulated combat lines. Requires combat.
    pub walker: bool,
    /// Explore tree children using softmax priors from the rollout policy.
    pub prior: bool,
    /// Score a finished game, and an evaluation, mostly by who wins: only [`SPEED_WEIGHT`] of
    /// the score is discounted by the turns it took ([`TURN_DISCOUNT`]), so speed is worth at
    /// most 0.01 of a win. Without it the whole score is discounted, and a search drags out a
    /// lost game rather than play to a small chance of winning.
    pub bonus: bool,
    /// The root keeps the tuned values, and everything simulated plays and scores with the
    /// fitted ones ([`Knowledge::Fitted`], [`Family::rollout_policy`]). Requires `tuned`
    /// knowledge. With [`Options::fitroot`], it splits the `fitted` knowledge in two, to
    /// measure how much of that knowledge's match result came from each half.
    pub fitroll: bool,
    /// The root uses the fitted values ([`Family::root_policy`]), and everything simulated
    /// keeps the tuned ones. Requires `tuned` knowledge; see [`Options::fitroll`].
    pub fitroot: bool,
    /// The budgeted turn search ([`Method::TurnBudget`]) stops scoring a root move once the
    /// leader clearly beats it in the worlds both were scored in (three standard errors), so
    /// the work saved scores more worlds for the roots still in the race. The default's root
    /// and the leader are never dropped. Requires `turnbudget72`.
    pub race: bool,
    /// With [`Options::paired`], an anchored search stops growing its trees once the default
    /// answer leads on visits by more than the rest of the free rounds ([`FREE_ROUNDS`]) could
    /// overturn, and skips the last rounds whenever the default leads after the free rounds.
    /// Only a challenger that leads after the free rounds gets the paired check with the
    /// reserved work, so from then on the move is the default's. Without it the last rounds
    /// still run, and a challenger that first leads in them is checked with whatever work the
    /// trees left unspent. The ordinary stop rarely fires where two candidates' values stay
    /// close, such as passing against a minor instant-speed play outside the main phase, so
    /// those decisions spent the whole budget to play the default. Requires `paired` and
    /// excludes `means`, whose choice is not the candidate visited most.
    pub cede: bool,
    /// Scales the budgeted turn search's scoring world limit with the engine-step budget.
    /// At [`crate::DEEP_WORK`], it scores up to 4,096 worlds.
    pub scale_worlds: bool,
    /// At its own priority in its own main phase with an empty stack, the agent asks the win
    /// prover ([`crate::prove`]) for up to four wins through its next turn, from one world
    /// dealt from its observation, with half of an eighth of the decision's work
    /// ([`plan::PROVE_SHARE`]). The search gets the rest of the work but that eighth, and
    /// each proof is then replayed in worlds dealt from the observation, against every single
    /// response the opponent has, with the rest of the eighth ([`robust`]). The proof that
    /// survives most worlds, if it survives at least half of enough of them, becomes the
    /// agent's plan, whose answers it then gives at each of its decisions while the decision looks like the
    /// one the answer was planned at and the answer is among its candidates ([`plan::Plan`]).
    pub prove: bool,
    /// Simulated play follows the table's win goals ([`Rules::goals`]): it never casts a
    /// spell that empties its caster's library, picks the cards most relevant to a win when a
    /// search reaches beyond the library, and counters spells that win or empty a library.
    /// The root still scores such a cast. With `prove`, only an adopted plan casts it.
    pub goals: bool,
}

/// A searcher's settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Settings {
    pub family: Family,
    /// Engine steps a decision may spend.
    pub work: u64,
    /// Threads the trees grow on, at most one per tree. The moves do not depend on it.
    pub threads: u32,
    /// For benchmarks only: a search with fewer worlds than its method deals, which spends
    /// its steps in the same phases as the full search at a fraction of the work. `None`
    /// everywhere else.
    pub miniature: Option<Miniature>,
}

/// The world counts of a miniature search ([`Settings::miniature`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Miniature {
    /// The trees a PIMC decision plants, one world each, in place of the method's count.
    pub pimc_worlds: u16,
    /// The most worlds the turn search scores, in place of both its least count and its
    /// limit scaled with the work.
    pub scoring_worlds: u16,
}

impl fmt::Display for Family {
    /// `ismcts18/hidden/rollout/tuned`: method, sight, leaf, knowledge, then any options, as
    /// `pimc18/omniscient/rollout/tuned/anchor+mid`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.method {
            Method::Pimc { worlds } => write!(f, "pimc{worlds}")?,
            Method::Turn => write!(f, "turn72")?,
            Method::TurnBudget => write!(f, "turnbudget72")?,
            Method::Ismcts { trees } => write!(f, "ismcts{trees}")?,
        }
        let sight = match self.sight {
            Sight::Hidden => "hidden",
            Sight::Hands => "hands",
            Sight::Omniscient => "omniscient",
        };
        let knowledge = match self.knowledge {
            Knowledge::Estimate => "estimate",
            Knowledge::Tuned => "tuned",
            Knowledge::Fitted => "fitted",
        };
        write!(f, "/{sight}/")?;
        match self.leaf {
            Leaf::Rollout => write!(f, "rollout")?,
            Leaf::Cutoff { turns } => write!(f, "cut{turns}")?,
            Leaf::Eval => write!(f, "eval")?,
        }
        write!(f, "/{knowledge}")?;
        let options = self.options.to_name();
        if options.is_empty() {
            Ok(())
        } else {
            write!(f, "/{options}")
        }
    }
}

impl FromStr for Family {
    type Err = String;

    fn from_str(s: &str) -> Result<Family, String> {
        let bad = || {
            format!(
                "{s:?} is no family: method/sight/leaf/knowledge[/options], as \
                 ismcts18/hidden/rollout/tuned (pimcN, ismctsN, turn72 or turnbudget72; \
                 hidden, hands or omniscient; \
                 rollout, cutN or eval; estimate, tuned or fitted; options anchor, expert, \
                 guard, mid, means, hold, waste, combat, order, sure, paired, first, walker, prior, bonus, \
                 fitroll, fitroot, race, cede, scale-worlds, prove and goals joined by + in that order; expert, guard, sure and \
                 paired require anchor; first requires paired; walker requires combat; fitroll \
                 and fitroot require tuned, one at a time; race and scale-worlds require turnbudget72)"
            )
        };
        let parts: Vec<&str> = s.split('/').collect();
        let (&[method, sight, leaf, knowledge], options) = parts.split_at(4.min(parts.len()))
        else {
            return Err(bad());
        };
        let options = match options {
            [] => Options::default(),
            [named] => {
                let mut o = Options::default();
                for name in named.split('+') {
                    let flag = match name {
                        "anchor" => &mut o.anchor,
                        "expert" => &mut o.expert,
                        "guard" => &mut o.guard,
                        "mid" => &mut o.mid,
                        "means" => &mut o.means,
                        "hold" => &mut o.hold,
                        "waste" => &mut o.waste,
                        "combat" => &mut o.combat,
                        "order" => &mut o.order,
                        "sure" => &mut o.sure,
                        "paired" => &mut o.paired,
                        "first" => &mut o.first,
                        "walker" => &mut o.walker,
                        "prior" => &mut o.prior,
                        "bonus" => &mut o.bonus,
                        "fitroll" => &mut o.fitroll,
                        "fitroot" => &mut o.fitroot,
                        "race" => &mut o.race,
                        "cede" => &mut o.cede,
                        "scale-worlds" => &mut o.scale_worlds,
                        "prove" => &mut o.prove,
                        "goals" => &mut o.goals,
                        _ => return Err(bad()),
                    };
                    *flag = true;
                }
                // The canonical spelling also rejects repeated or out-of-order options.
                if o.to_name() != *named
                    || ((o.expert || o.guard || o.sure || o.paired) && !o.anchor)
                    || (o.first && !o.paired)
                    || (o.walker && !o.combat)
                {
                    return Err(bad());
                }
                o
            }
            _ => return Err(bad()),
        };
        let count = |rest: &str| rest.parse::<u16>().ok().filter(|&n| n > 0);
        let method = if let Some(n) = method.strip_prefix("pimc").and_then(count) {
            Method::Pimc { worlds: n }
        } else if let Some(n) = method.strip_prefix("ismcts").and_then(count) {
            Method::Ismcts { trees: n }
        } else if method == "turn72" {
            Method::Turn
        } else if method == "turnbudget72" {
            Method::TurnBudget
        } else {
            return Err(bad());
        };
        let sight = match sight {
            "hidden" => Sight::Hidden,
            "hands" => Sight::Hands,
            "omniscient" => Sight::Omniscient,
            _ => return Err(bad()),
        };
        let leaf = match leaf {
            "rollout" => Leaf::Rollout,
            "eval" => Leaf::Eval,
            cut => match cut.strip_prefix("cut").and_then(|n| n.parse::<u8>().ok()) {
                Some(turns) if turns > 0 => Leaf::Cutoff { turns },
                _ => return Err(bad()),
            },
        };
        let knowledge = match knowledge {
            "estimate" => Knowledge::Estimate,
            "tuned" => Knowledge::Tuned,
            "fitted" => Knowledge::Fitted,
            _ => return Err(bad()),
        };
        requirements(s, options, method, knowledge)?;
        Ok(Family {
            method,
            sight,
            leaf,
            knowledge,
            options,
        })
    }
}

/// Checks that [`Options::fitroll`] and [`Options::fitroot`] in the family named `s` are
/// set on `tuned` knowledge, and not both. [`Options::race`] and [`Options::scale_worlds`]
/// require `turnbudget72`. [`Options::cede`] requires `paired` and excludes `means`.
fn requirements(
    s: &str,
    options: Options,
    method: Method,
    knowledge: Knowledge,
) -> Result<(), String> {
    if options.race && method != Method::TurnBudget {
        return Err(format!(
            "{s:?}: race drops losing root moves from the budgeted turn search's scoring \
             worlds, so it requires the method turnbudget72"
        ));
    }
    if options.scale_worlds && method != Method::TurnBudget {
        return Err(format!(
            "{s:?}: scale-worlds changes the budgeted turn search's scoring world limit, \
             so it requires the method turnbudget72"
        ));
    }
    if options.cede && (!options.paired || options.means) {
        return Err(format!(
            "{s:?}: cede stops the search once no challenger can still reach the paired \
             check, so it requires paired, and it reads the candidate visited most, which \
             means replaces, so it excludes means"
        ));
    }
    if options.fitroll && options.fitroot {
        return Err(format!(
            "{s:?}: fitroll and fitroot together put fitted values both at the root and in \
             the simulations, which is the fitted knowledge: name it \
             .../fitted/... without either option"
        ));
    }
    if (options.fitroll || options.fitroot) && knowledge != Knowledge::Tuned {
        return Err(format!(
            "{s:?}: fitroll and fitroot replace the tuned values in one half of the search \
             with the fitted ones, so they require tuned knowledge"
        ));
    }
    Ok(())
}

impl Options {
    /// The options as a family's name spells them, joined by `+` in this order:
    /// `anchor+expert+guard+mid+means+hold+waste+combat+order+sure+paired+first+walker+prior`
    /// `+bonus+fitroll+fitroot+race+cede+scale-worlds+prove+goals`; empty for none.
    fn to_name(self) -> String {
        [
            (self.anchor, "anchor"),
            (self.expert, "expert"),
            (self.guard, "guard"),
            (self.mid, "mid"),
            (self.means, "means"),
            (self.hold, "hold"),
            (self.waste, "waste"),
            (self.combat, "combat"),
            (self.order, "order"),
            (self.sure, "sure"),
            (self.paired, "paired"),
            (self.first, "first"),
            (self.walker, "walker"),
            (self.prior, "prior"),
            (self.bonus, "bonus"),
            (self.fitroll, "fitroll"),
            (self.fitroot, "fitroot"),
            (self.race, "race"),
            (self.cede, "cede"),
            (self.scale_worlds, "scale-worlds"),
            (self.prove, "prove"),
            (self.goals, "goals"),
        ]
        .into_iter()
        .filter_map(|(on, name)| on.then_some(name))
        .collect::<Vec<_>>()
        .join("+")
    }

    pub(super) fn rules(self) -> Rules {
        Rules {
            hold: self.hold,
            waste: self.waste,
            walker: self.walker,
            goals: self.goals,
        }
    }
}
