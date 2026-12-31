//! The definition checks of what enters as a copy, a form or turned face up, and of the
//! exceptions and changes that a replacement names.

use crate::check::{Amount, Checked, Malformed, Objects, Rewrite, Scope, Zone};
use crate::continuous::Duration;
use crate::continuous::Replaced;
use crate::effect::CopyChange;
use crate::index::ExceptIx;

impl Scope<'_> {
    /// Whether a permanent can enter as a copy so: with an exception that the face lists, of
    /// something in `zone`, for `duration`.
    pub(super) const fn enters_as_copy(
        self,
        except: Option<ExceptIx>,
        zone: Zone,
        duration: Duration,
    ) -> Checked {
        if let Some(ix) = except {
            if ix.index() >= self.face.excepts.len() {
                return Err(Malformed::Copy);
            }
            // A creature's exception is another of the face's, with no condition of its own.
            let changes = self.face.excepts[ix.index()].0;
            let mut conditional = false;
            let mut i = 0;
            while i < changes.len() {
                if let CopyChange::IfCreature { except, count, .. } = changes[i] {
                    if conditional || count == 0 || !plain_exception(self.face, except) {
                        return Err(Malformed::Copy);
                    }
                    conditional = true;
                }
                i += 1;
            }
        }
        // The engine ends a copy effect a permanent entered with at cleanup, or as the
        // permanent is turned face down.
        if !matches!(zone, Zone::Battlefield | Zone::Graveyard | Zone::Exile)
            || !matches!(
                duration,
                Duration::Indefinite | Duration::EndOfTurn | Duration::UntilTurnedFaceDown
            )
        {
            return Err(Malformed::Copy);
        }
        Ok(())
    }

    /// Whether each of `forms`, of which there are two or more, is an exception of the face that
    /// says a power and toughness and then nothing but keywords, as the chooser names a form.
    pub(super) const fn forms(self, forms: &[ExceptIx]) -> Checked {
        if forms.len() < 2 {
            return Err(Malformed::Copy);
        }
        let mut i = 0;
        while i < forms.len() {
            if forms[i].index() >= self.face.excepts.len() {
                return Err(Malformed::Copy);
            }
            match self.face.excepts[forms[i].index()].0 {
                [CopyChange::PowerToughness(..)]
                | [
                    CopyChange::PowerToughness(..),
                    CopyChange::AddKeywords(_) | CopyChange::AddSubtype(_),
                ]
                | [
                    CopyChange::PowerToughness(..),
                    CopyChange::AddSubtype(_),
                    CopyChange::AddKeywords(_),
                ] => {}
                _ => return Err(Malformed::Copy),
            }
            i += 1;
        }
        Ok(())
    }

    /// Whether `rewrite` is something a permanent can do as it is turned face up. It is on the
    /// battlefield already and no spell became it then, so an amount that counts a spell's costs or
    /// the cards exiled to pay them says nothing of it.
    pub(super) const fn as_turned_up(self, rewrite: Rewrite) -> Checked {
        if let Rewrite::EntersAsForm(forms) = rewrite {
            return self.forms(forms);
        }
        if let Rewrite::MayAttachTo(among) = rewrite {
            return self.filter(among);
        }
        if let Rewrite::EnterAsCopy {
            zone: Zone::Battlefield,
            tapped: false,
            except,
            when_you_do: None,
            duration,
            type_counters: &[],
            ..
        } = rewrite
        {
            return self.enters_as_copy(except, Zone::Battlefield, duration);
        }
        if matches!(
            rewrite,
            Rewrite::EntersWithCounters(
                _,
                Amount::Fixed(1..)
                    | Amount::Count(
                        Objects::All {
                            zone: Zone::Battlefield,
                            ..
                        } | Objects::Other(Objects::All {
                            zone: Zone::Battlefield,
                            ..
                        }),
                    ),
            )
        ) {
            Ok(())
        } else {
            Err(Malformed::EntersWith)
        }
    }
}

/// Copies made outside entry cannot evaluate an as-this-enters condition.
pub(in crate::check) const fn plain_exception(face: &crate::Face, ix: ExceptIx) -> bool {
    if ix.index() >= face.excepts.len() {
        return false;
    }
    let changes = face.excepts[ix.index()].0;
    let mut i = 0;
    while i < changes.len() {
        if matches!(changes[i], CopyChange::IfCreature { .. }) {
            return false;
        }
        i += 1;
    }
    true
}

/// Whether `effect` may make its copies with the exception at `ix`. Only a permanent that becomes
/// a copy, or enters as one, has a color to keep ([`CopyChange::KeepColors`]): a token or a copy of
/// a spell is created as the copy.
pub(in crate::check) const fn made_exception(
    face: &crate::Face,
    effect: &crate::Effect,
    ix: ExceptIx,
) -> bool {
    plain_exception(face, ix)
        && (matches!(effect, crate::Effect::BecomeCopy { .. }) || !keeps_colors(face, ix))
}

/// Whether the exception at `ix` keeps the copying object's own color.
pub(in crate::check) const fn keeps_colors(face: &crate::Face, ix: ExceptIx) -> bool {
    let changes = face.excepts[ix.index()].0;
    let mut i = 0;
    while i < changes.len() {
        if matches!(changes[i], CopyChange::KeepColors) {
            return true;
        }
        i += 1;
    }
    false
}

/// Whether only "would die" asks what the permanent with the ability dealt damage to this turn
/// ([`crate::Filter::DealtDamageByThisThisTurn`]). Its reader passes that permanent as X, so
/// nothing else in the filter may read X.
#[expect(
    clippy::wildcard_enum_match_arm,
    reason = "every other event has no filter of the objects it happens to"
)]
pub(super) const fn damaged_by_this(replaces: Replaced) -> Checked {
    let (filter, dies) = match replaces {
        Replaced::Dies(filter) => (filter, true),
        Replaced::PutInto(filter, _)
        | Replaced::PutIntoNotCycled(filter, _)
        | Replaced::Enters {
            objects: filter, ..
        }
        | Replaced::EntersNotCastFromHand(filter)
        | Replaced::EntersPlayed(filter)
        | Replaced::EntersFromExile(filter)
        | Replaced::EntersFor {
            objects: filter, ..
        }
        | Replaced::Counters {
            objects: filter, ..
        }
        | Replaced::ModularCounters(filter)
        | Replaced::Explore(filter)
        | Replaced::Connive(filter)
        | Replaced::AllLoyaltyFromDamage(filter)
        | Replaced::DestroyedMatching(filter)
        | Replaced::UntapsInUntapStep(filter)
        | Replaced::NextEnter(filter) => (filter, false),
        _ => return Ok(()),
    };
    if filter.reads_banded_with() {
        return Err(crate::check::scope::BANDED_ELSEWHERE);
    }
    if (filter.reads_damaged_by() || filter.reads_damaged_by_host())
        && (!dies
            || filter.chosen_values() > 0
            || filter.stat_values() > 0
            || filter.reads_spell_targets()
            || filter.reads_block())
    {
        return Err(Malformed::NotYet(
            "a permanent dealt damage by this in a replacement of an event other than dying",
        ));
    }
    Ok(())
}

/// Whether each of `changes` is one that [`Rewrite::EnterModified`] can give an entering permanent:
/// a card type or subtype in addition to its others, or a fixed base power and toughness. None of
/// them takes away or adds an ability that the entry itself would have to read.
pub(super) const fn gives_types(changes: &[crate::Modification]) -> bool {
    let mut i = 0;
    while i < changes.len() {
        if !matches!(
            changes[i],
            crate::Modification::AddTypes(_)
                | crate::Modification::AddSubtypeWord(_)
                | crate::Modification::SetBasePt(&Amount::Fixed(_), &Amount::Fixed(_))
        ) {
            return false;
        }
        i += 1;
    }
    true
}
