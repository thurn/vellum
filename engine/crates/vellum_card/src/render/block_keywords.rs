//! The keywords about blocks, flanking, bushido N, rampage N and provoke, as Oracle prints
//! them.

use super::Ctx;
use crate::ability::Ability;
use crate::characteristics::Keywords;
use crate::continuous::Modification;
use crate::definition::Face;

/// Flanking's, bushido's, rampage's or provoke's whole ability as its keyword, with Oracle's reminder text when
/// `reminder` is set: "Bushido 2 (Whenever this creature blocks or becomes blocked, it gets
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
    /// says "gains flanking" or "gains decayed".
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

impl Ctx {
    /// "Blocking it", with what [`crate::Amount::Blockers`] leaves out of its count: nothing,
    /// " beyond the first" or " beyond the first two".
    pub(super) fn blocking(&mut self, of: crate::effect::Objects, beyond: u8) -> String {
        let of = self.objects(of);
        match beyond {
            0 => format!("blocking {of}"),
            1 => format!("blocking {of} beyond the first"),
            n => format!("blocking {of} beyond the first {}", super::words::number(n)),
        }
    }
}
