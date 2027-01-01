//! A [`LayerChange`] in another layout: whether its numbers fit, and the change there.
//!
//! Implements: none. Carries the changes of resolved effects from one layout to another.

use super::{LayerChange, LentOne};
use crate::fit::{Misfit, fits_number};
use crate::ids::SlotId as _;
use crate::layout::{Layout, Number};
use crate::object::ObjectRef;
use crate::relayout::number;

impl<L: Layout> LayerChange<L> {
    /// Whether this change's numbers fit layout `M`.
    pub(crate) fn fits<M: Layout>(self) -> Result<(), Misfit> {
        match self {
            LayerChange::DefinedPower(p) | LayerChange::SetBasePower(p) => {
                fits_number::<M::Pt>("effect power", p.to_i64())
            }
            LayerChange::DefinedToughness(t) | LayerChange::SetBaseToughness(t) => {
                fits_number::<M::Pt>("effect toughness", t.to_i64())
            }
            LayerChange::SetBasePt(p, t)
            | LayerChange::SetStickerPt(p, t)
            | LayerChange::ModifyPt(p, t)
            | LayerChange::DefinedPt(p, t) => {
                fits_number::<M::Pt>("effect power", p.to_i64())?;
                fits_number::<M::Pt>("effect toughness", t.to_i64())
            }
            // The object may have left the game since, so the check of the game's objects does
            // not cover its slot.
            LayerChange::LendCard { of, one, .. } => {
                let granter = one.and_then(|one| one.granter).map(|granter| granter.slot);
                if [Some(of), granter]
                    .into_iter()
                    .flatten()
                    .all(|slot| slot.to::<M::Slot>().is_some())
                {
                    Ok(())
                } else {
                    Err(Misfit::PoolTooSmall {
                        slots: M::Slot::COUNT - M::Slot::POOL,
                    })
                }
            }
            LayerChange::Control(_)
            | LayerChange::AddTypes(_)
            | LayerChange::AddSupertypes(_)
            | LayerChange::RemoveSupertypes(_)
            | LayerChange::RemoveSubtype(_)
            | LayerChange::RemoveTypes(_)
            | LayerChange::SetTypes(_)
            | LayerChange::AddSubtype(_)
            | LayerChange::SetSubtype(_)
            | LayerChange::LoseCreatureTypes
            | LayerChange::SetLandTypes(_)
            | LayerChange::AddKeywords(_)
            | LayerChange::Grant(..)
            | LayerChange::GrantAbout { .. }
            | LayerChange::SetColors(_)
            | LayerChange::AddColors(_)
            | LayerChange::LoseAllAbilities
            | LayerChange::LoseNonManaAbilities
            | LayerChange::LoseLandTypes
            | LayerChange::LoseAbility(_)
            | LayerChange::LoseThisAbility(_)
            | LayerChange::LoseKeywords(_)
            | LayerChange::LoseProtection
            | LayerChange::LoseProtectionFrom(_)
            | LayerChange::LoseBandsWithOther
            | LayerChange::LoseWard
            | LayerChange::LoseLandwalk
            | LayerChange::ForbidKeywords(_)
            | LayerChange::SwitchPt
            | LayerChange::Read { .. }
            | LayerChange::AddProtection(_)
            | LayerChange::ProtectChosen { .. }
            | LayerChange::Protect { .. }
            | LayerChange::GrantEscape
            | LayerChange::GrantRetrace
            | LayerChange::GrantJumpStart
            | LayerChange::GrantBeamMeUp
            | LayerChange::GrantMiracle
            | LayerChange::GrantDredge
            | LayerChange::GrantMayhem
            | LayerChange::AddEveryBasicLandType
            | LayerChange::AddEveryNonbasicLandType
            | LayerChange::AddEveryLandType
            | LayerChange::GrantFlashback
            | LayerChange::GrantToCards
            | LayerChange::GrantEncoreForManaValue
            | LayerChange::AddEveryCreatureType
            | LayerChange::SetName(_)
            | LayerChange::Lend { .. } => Ok(()),
        }
    }

    /// This change in layout `M`.
    pub(crate) fn relayout<M: Layout>(self) -> LayerChange<M> {
        match self {
            LayerChange::Control(p) => LayerChange::Control(p),
            LayerChange::AddTypes(t) => LayerChange::AddTypes(t),
            LayerChange::AddSupertypes(set) => LayerChange::AddSupertypes(set),
            LayerChange::RemoveSupertypes(set) => LayerChange::RemoveSupertypes(set),
            LayerChange::RemoveTypes(t) => LayerChange::RemoveTypes(t),
            LayerChange::RemoveSubtype(s) => LayerChange::RemoveSubtype(s),
            LayerChange::SetTypes(t) => LayerChange::SetTypes(t),
            LayerChange::AddSubtype(s) => LayerChange::AddSubtype(s),
            LayerChange::SetSubtype(s) => LayerChange::SetSubtype(s),
            LayerChange::LoseCreatureTypes => LayerChange::LoseCreatureTypes,
            LayerChange::SetLandTypes(t) => LayerChange::SetLandTypes(t),
            LayerChange::AddKeywords(k) => LayerChange::AddKeywords(k),
            LayerChange::Grant(g, words) => LayerChange::Grant(g, words),
            LayerChange::GrantAbout {
                grant,
                player,
                words,
            } => LayerChange::GrantAbout {
                grant,
                player,
                words,
            },
            LayerChange::SetColors(c) => LayerChange::SetColors(c),
            LayerChange::AddColors(c) => LayerChange::AddColors(c),
            LayerChange::LoseAllAbilities => LayerChange::LoseAllAbilities,
            LayerChange::LoseNonManaAbilities => LayerChange::LoseNonManaAbilities,
            LayerChange::LoseLandTypes => LayerChange::LoseLandTypes,
            LayerChange::LoseAbility(a) => LayerChange::LoseAbility(a),
            LayerChange::LoseThisAbility(lost) => LayerChange::LoseThisAbility(lost.relayout()),
            LayerChange::LoseKeywords(k) => LayerChange::LoseKeywords(k),
            LayerChange::LoseProtection => LayerChange::LoseProtection,
            LayerChange::LoseProtectionFrom(c) => LayerChange::LoseProtectionFrom(c),
            LayerChange::LoseWard => LayerChange::LoseWard,
            LayerChange::LoseLandwalk => LayerChange::LoseLandwalk,
            LayerChange::LoseBandsWithOther => LayerChange::LoseBandsWithOther,
            LayerChange::ForbidKeywords(k) => LayerChange::ForbidKeywords(k),
            LayerChange::DefinedPower(p) => LayerChange::DefinedPower(number(p)),
            LayerChange::DefinedToughness(t) => LayerChange::DefinedToughness(number(t)),
            LayerChange::SetBasePt(p, t) => LayerChange::SetBasePt(number(p), number(t)),
            LayerChange::SetStickerPt(p, t) => LayerChange::SetStickerPt(number(p), number(t)),
            LayerChange::ModifyPt(p, t) => LayerChange::ModifyPt(number(p), number(t)),
            LayerChange::SetBasePower(p) => LayerChange::SetBasePower(number(p)),
            LayerChange::SetBaseToughness(t) => LayerChange::SetBaseToughness(number(t)),
            LayerChange::GrantFlashback => LayerChange::GrantFlashback,
            LayerChange::GrantToCards => LayerChange::GrantToCards,
            LayerChange::GrantEncoreForManaValue => LayerChange::GrantEncoreForManaValue,
            LayerChange::SetName(number) => LayerChange::SetName(number),
            LayerChange::SwitchPt => LayerChange::SwitchPt,
            LayerChange::Read {
                layer,
                face,
                ability,
                part,
            } => LayerChange::Read {
                layer,
                face,
                ability,
                part,
            },
            LayerChange::DefinedPt(p, t) => LayerChange::DefinedPt(number(p), number(t)),
            LayerChange::AddProtection(c) => LayerChange::AddProtection(c),
            LayerChange::Protect { number, you, words } => {
                LayerChange::Protect { number, you, words }
            }
            LayerChange::ProtectChosen {
                number,
                you,
                chosen,
            } => LayerChange::ProtectChosen {
                number,
                you,
                chosen: chosen.relayout(),
            },
            LayerChange::GrantEscape => LayerChange::GrantEscape,
            LayerChange::GrantRetrace => LayerChange::GrantRetrace,
            LayerChange::GrantJumpStart => LayerChange::GrantJumpStart,
            LayerChange::GrantBeamMeUp => LayerChange::GrantBeamMeUp,
            LayerChange::GrantMiracle => LayerChange::GrantMiracle,
            LayerChange::GrantMayhem => LayerChange::GrantMayhem,
            LayerChange::GrantDredge => LayerChange::GrantDredge,
            LayerChange::AddEveryCreatureType => LayerChange::AddEveryCreatureType,
            LayerChange::AddEveryBasicLandType => LayerChange::AddEveryBasicLandType,
            LayerChange::AddEveryNonbasicLandType => LayerChange::AddEveryNonbasicLandType,
            LayerChange::AddEveryLandType => LayerChange::AddEveryLandType,
            LayerChange::Lend {
                face,
                ability,
                part,
            } => LayerChange::Lend {
                face,
                ability,
                part,
            },
            LayerChange::LendCard {
                card,
                of,
                which,
                one,
            } => LayerChange::LendCard {
                card: crate::relayout::card(card),
                of: crate::relayout::slot(of),
                which,
                one: one.map(|one| LentOne {
                    face: one.face,
                    ability: one.ability,
                    granter: one.granter.map(|granter| ObjectRef {
                        slot: crate::relayout::slot(granter.slot),
                        incarnation: granter.incarnation,
                    }),
                }),
            },
        }
    }
}
