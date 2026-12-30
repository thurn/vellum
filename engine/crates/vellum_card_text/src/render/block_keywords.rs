//! The keywords about blocks, flanking, bushido N, rampage N, frenzy N and provoke, as Oracle
//! prints them.

use super::Ctx;
use crate::ability::{Ability, Behavior};
use crate::characteristics::Keywords;
use crate::continuous::Modification;
use crate::definition::Face;
use crate::effect::{Amount, Effect, Objects};

/// Flanking's, bushido's, rampage's, frenzy's or provoke's whole ability as its keyword, with
/// Oracle's reminder text when `reminder` is set: "Bushido 2 (Whenever this creature blocks or becomes blocked, it gets
/// +2/+2 until end of turn.)".
pub(super) fn block_keyword(ability: &Ability, reminder: bool) -> Option<String> {
    if ability.is_flanking() {
        return Some(if reminder {
            "Flanking (Whenever a creature without flanking blocks this creature, the blocking \
             creature gets -1/-1 until end of turn.)"
                .to_owned()
        } else {
            "Flanking".to_owned()
        });
    }
    if let Some(n) = ability.rampage_n() {
        return Some(if reminder {
            format!(
                "Rampage {n} (Whenever this creature becomes blocked, it gets +{n}/+{n} until \
                 end of turn for each creature blocking it beyond the first.)"
            )
        } else {
            format!("Rampage {n}")
        });
    }
    if let Some(n) = ability.frenzy_n() {
        return Some(if reminder {
            format!(
                "Frenzy {n} (Whenever this creature attacks and isn't blocked, it gets +{n}/+0 \
                 until end of turn.)"
            )
        } else {
            format!("Frenzy {n}")
        });
    }
    if ability.is_provoke() {
        return Some(if reminder {
            "Provoke (Whenever this creature attacks, you may have target creature defending \
             player controls untap and block it if able.)"
                .to_owned()
        } else {
            "Provoke".to_owned()
        });
    }
    let n = ability.bushido_n()?;
    Some(if reminder {
        format!(
            "Bushido {n} (Whenever this creature blocks or becomes blocked, it gets +{n}/+{n} \
             until end of turn.)"
        )
    } else {
        format!("Bushido {n}")
    })
}

/// Whether `ability` of `face` says nothing in the face's text: flanking or decayed on a face
/// whose keyword line already says "Flanking" or "Decayed" from [`Keywords::FLANKING`] or
/// [`Keywords::DECAYED`].
pub(in crate::render) fn said_by_keywords(face: &Face, ability: &Ability) -> bool {
    (face.keywords.contains(Keywords::FLANKING) && ability.is_flanking())
        || (face.keywords.contains(Keywords::DECAYED) && ability.is_decayed())
}

impl Ctx {
    /// Whether `modification`, one of `modifications`, says nothing: the grant of flanking's
    /// or decayed's ability beside the [`Modification::AddKeywords`] of its bit, which already
    /// says "gains flanking" or "gains decayed", that of vanishing's last-counter trigger
    /// beside the grant of its upkeep trigger, which says "gains vanishing" (see CR 702.63b), and
    /// that of unleash's second ability beside its first.
    pub(super) fn said_by_keyword_grant(
        &self,
        modification: Modification,
        modifications: &[Modification],
    ) -> bool {
        let Modification::Grant(ix) = modification else {
            return false;
        };
        let Some(granted) = self.face.and_then(|face| face.grants.get(ix.index())) else {
            return false;
        };
        let has_effect = |ability: &Ability, said: &Effect| matches!(ability.body(), Behavior::Data(effect) if core::ptr::eq(effect, said));
        if has_effect(granted, &crate::ability::VANISHING_SACRIFICE) {
            return modifications.iter().any(|m| {
                matches!(m, Modification::Grant(other)
                if self.face.and_then(|face| face.grants.get(other.index())).is_some_and(
                    |other| has_effect(other, &crate::ability::VANISHING_UPKEEP)
                ))
            });
        }
        // Unleash's two abilities are one keyword (see CR 702.98a), which its replacement says.
        if (granted.rule()).is_some_and(|rule| {
            core::ptr::eq(rule, &raw const crate::ability::UNLEASHED_CANT_BLOCK)
        }) {
            return modifications.iter().any(|m| {
                matches!(m, Modification::Grant(other)
                if (self.face.and_then(|face| face.grants.get(other.index())))
                    .and_then(Ability::replacement)
                    .is_some_and(|said| core::ptr::eq(said, &raw const crate::ability::UNLEASH)))
            });
        }
        let bit = if granted.is_flanking() {
            Keywords::FLANKING
        } else if granted.is_decayed() {
            Keywords::DECAYED
        } else {
            return false;
        };
        modifications
            .iter()
            .any(|m| matches!(m, Modification::AddKeywords(keywords) if keywords.contains(bit)))
    }
}

/// What a count leaves out of what it counts: "beyond the first" or "beyond the first two".
pub(super) fn beyond(left_out: u8) -> String {
    if left_out == 1 {
        "beyond the first".to_owned()
    } else {
        format!("beyond the first {}", super::words::number(left_out))
    }
}

/// Power and toughness that each change by a number for each of the same objects.
pub(super) struct ForEach {
    /// How much each object changes power and toughness by.
    pub(super) by: (u8, u8),
    pub(super) objects: Objects,
    /// How many of the objects change nothing: 1 for "beyond the first".
    pub(super) left_out: u8,
}

/// The change by `power` and `toughness` as a number for each of the same objects, where the two
/// numbers differ or some objects are left out: "+2/+1 for each creature blocking it" and "+1/+1
/// for each creature blocking it beyond the first".
pub(super) fn for_each(power: Amount, toughness: Amount) -> Option<ForEach> {
    let side = |amount: Amount| {
        let (by, counted) = if let Amount::Times(n, of) = amount {
            (n, *of)
        } else {
            (1, amount)
        };
        match counted {
            Amount::Count(objects) => Some((by, *objects, 0)),
            Amount::Difference(Amount::Count(objects), &Amount::Fixed(n)) => {
                Some((by, **objects, n))
            }
            _ => None,
        }
    };
    let ((p, objects, left_out), (t, others, out)) = (side(power)?, side(toughness)?);
    ((objects, left_out) == (others, out) && (p != t || left_out > 0)).then_some(ForEach {
        by: (p, t),
        objects,
        left_out,
    })
}
