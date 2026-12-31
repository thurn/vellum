//! What a change does to each permanent once the amounts its static ability reads are read
//! ([`LayerChange::Read`]).

use vellum_card::Modification;
use vellum_kernel::derive::Rederive;

use super::amounts::{self, defined};
use super::borrowed::{self, borrow_keywords, borrows_colors, borrows_protection};
use super::{Reader, reads_each, stickers};
use crate::fixed::Full;
use crate::layout::Layout;
use crate::state::LayerChange;
use crate::table::GameTable;

/// `change` with any amount it reads ([`LayerChange::Read`]) read now by `by`, which reads
/// the static ability the change is part of: what it does to each permanent it applies to.
pub(in crate::continuous::layers) fn settle<L: Layout>(
    s: &mut Rederive<'_, L>,
    t: &GameTable,
    source: L::Card,
    change: LayerChange<L>,
    by: Option<Reader>,
) -> Result<LayerChange<L>, Full> {
    match change {
        // One that reads each permanent is read as it changes each: what it does depends on
        // nothing that layer 7 changes, a permanent's mana value or its creature types.
        LayerChange::Read { .. } if reads_each::<L>(t, source, change) => Ok(change),
        // A borrowed protection is read of cards off the battlefield, which no layer changes, and
        // each permanent is given it apart ([`borrowed::protect`]).
        LayerChange::Read { .. } if borrows_protection(t, source, change).is_some() => Ok(change),
        // What the stickers on some objects print is given apart too ([`stickers::grant_printed`]).
        LayerChange::Read { .. } if stickers::gives(t, source, change).is_some() => Ok(change),
        // So are the creature types borrowed from cards in exile ([`borrowed::creature_types`]).
        LayerChange::Read {
            layer: vellum_card::Layer::Type,
            ..
        } => Ok(change),
        // Every permanent is given protection from the same colors.
        LayerChange::Read { .. } if let Some(from) = borrows_colors(t, source, change) => {
            Ok(borrowed::protecting_colors(s, t, from, by))
        }
        LayerChange::Read { .. } => read(s, t, source, change, by, None),
        // A static ability's "you control" names its permanent's controller as layer 2 has
        // it so far ([CR 613.1b]): "Layer 2: Control-changing effects are applied." So
        // whoever gains control of Control Magic gains control of the creature it enchants.
        //
        // [CR 613.1b]: https://yawgatog.com/resources/magic-rules/#R6131b
        // "The monarch controls enchanted creature" keeps the player it was listed with.
        LayerChange::Control(listed) if let Some(by) = by => Ok(LayerChange::Control(
            super::super::listing::controller::<L>(t, source, listed, by.you),
        )),
        change @ (LayerChange::Control(_)
        | LayerChange::AddTypes(_)
        | LayerChange::AddSupertypes(_)
        | LayerChange::RemoveSupertypes(_)
        | LayerChange::RemoveSubtype(_)
        | LayerChange::RemoveTypes(_)
        | LayerChange::SetTypes(_)
        | LayerChange::AddSubtype(_)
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
        | LayerChange::LoseKeywords(_)
        | LayerChange::LoseProtectionFrom(_)
        | LayerChange::LoseProtection
        | LayerChange::LoseBandsWithOther
        | LayerChange::LoseWard
        | LayerChange::LoseLandwalk
        | LayerChange::ForbidKeywords(_)
        | LayerChange::DefinedPower(_)
        | LayerChange::DefinedToughness(_)
        | LayerChange::SetBasePt(..)
        | LayerChange::SetBasePower(_)
        | LayerChange::SetStickerPt(..)
        | LayerChange::SetBaseToughness(_)
        | LayerChange::ModifyPt(..)
        | LayerChange::SwitchPt
        | LayerChange::SetSubtype(_)
        | LayerChange::LoseCreatureTypes
        | LayerChange::DefinedPt(..)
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
        | LayerChange::LendCard { .. }
        | LayerChange::Lend { .. }) => Ok(change),
    }
}

/// The change `change`, a [`LayerChange::Read`] naming a part of a static ability of
/// `source`, makes, its amounts read now by `by`, which reads the ability, and of `member`, the permanent it changes, for one that reads each
/// ([`vellum_kernel::static_ability::reads_each`]): a characteristic-defining power ([CR 613.4a]): "Layer 7a: Effects from
/// characteristic-defining abilities that define power and/or toughness are applied", or a
/// base power and toughness ([CR 613.4b]): "Layer 7b: Effects that set power and/or
/// toughness to a specific number or value are applied." The layers before are done for
/// every permanent by now, so a count sees each one's final types and controller.
///
/// [CR 613.4a]: https://yawgatog.com/resources/magic-rules/#R6134a
/// [CR 613.4b]: https://yawgatog.com/resources/magic-rules/#R6134b
#[inline(never)]
pub(super) fn read<L: Layout>(
    s: &Rederive<'_, L>,
    t: &GameTable,
    source: L::Card,
    change: LayerChange<L>,
    by: Option<Reader>,
    member: Option<L::Slot>,
) -> Result<LayerChange<L>, Full> {
    let LayerChange::Read {
        face,
        ability,
        part,
        ..
    } = change
    else {
        unreachable!("only a part whose amounts the layers read is read");
    };
    let said_by = super::super::granted::read_by::<L>(t, source, face, ability);
    let (Some(spec), Some(by)) = (said_by.layer(), by) else {
        unreachable!("a static ability's part names its ability and its controller");
    };
    let modification = &spec.modifications[usize::from(part)];
    let sets = !matches!(modification, Modification::ModifyPtBy { .. });
    let number = |amount| {
        let amount = s.amount_this_turn(amount, Some(by.you));
        let reader = by.at.map(|at| s.battlefield()[at]);
        if let Some(value) = s.chosen_definition(amount, reader) {
            return <L::Pt as vellum_kernel::Number>::try_from_i64(value).ok_or(Full::here());
        }
        if let Some(value) = amounts::signed_of_exiled(s, t, amount, by, member, sets)? {
            return <L::Pt as vellum_kernel::Number>::try_from_i64(value).ok_or(Full::here());
        }
        if let Some(value) = s.signed_definition(amount, Some(by.you)) {
            return <L::Pt as vellum_kernel::Number>::try_from_i64(value).ok_or(Full::here());
        }
        let value = defined(s, t, amount, by, member)?;
        <L::Pt as vellum_kernel::Number>::try_from_usize(value).ok_or(Full::here())
    };
    Ok(match *modification {
        Modification::DefinePt {
            power: Some(power),
            toughness: None,
        } => LayerChange::DefinedPower(number(power)?),
        Modification::DefinePt {
            power: None,
            toughness: Some(toughness),
        } => LayerChange::DefinedToughness(number(toughness)?),
        Modification::DefinePt {
            power: Some(power),
            toughness: Some(toughness),
        } => LayerChange::DefinedPt(number(power)?, number(toughness)?),
        Modification::DefinePt {
            power: None,
            toughness: None,
        } => unreachable!("the definition check refuses a definition of neither number"),
        Modification::SetBasePt(power, toughness) => {
            LayerChange::SetBasePt(number(power)?, number(toughness)?)
        }
        Modification::SetBasePower(power) => LayerChange::SetBasePower(number(power)?),
        Modification::SetBaseToughness(toughness) => {
            LayerChange::SetBaseToughness(number(toughness)?)
        }
        // "Gets -X/-X" lowers by what the amount reads (see CR 613.4c).
        Modification::ModifyPtBy {
            power,
            toughness,
            signs,
        } => {
            let signed = |amount, lowers: bool| {
                let value = number(amount)?;
                Ok::<_, Full>(if lowers { -value } else { value })
            };
            LayerChange::ModifyPt(
                signed(power, signs.lowers_power())?,
                signed(toughness, signs.lowers_toughness())?,
            )
        }
        // "Has flying as long as a card exiled with it has flying..." (see CR 607.2a, CR 613.1f).
        Modification::BorrowKeywords { keywords, from } => {
            LayerChange::AddKeywords(borrow_keywords(s, t, keywords, *from, by))
        }
        Modification::HexproofFromOwnColors => {
            LayerChange::AddKeywords(borrowed::own_hexproof(s, amounts::read_member(member)))
        }
        Modification::BorrowProtection(_)
        | Modification::BorrowColorProtection(_)
        | Modification::StickerAbilities(_)
        | Modification::CopyCreatureTypesFrom(_) => {
            unreachable!("`borrowed` applies what an ability takes from other objects")
        }
        Modification::Control
        | Modification::AddTypes(_)
        | Modification::AddSupertypes(_)
        | Modification::RemoveSupertypes(_)
        | Modification::RemoveSubtype(_)
        | Modification::RemoveTypes(_)
        | Modification::SetTypes(_)
        | Modification::AddSubtypeWord(_)
        | Modification::SetSubtypeWord(_)
        | Modification::SetLandTypeWords(_)
        | Modification::AddKeywords(_)
        | Modification::Grant(_)
        | Modification::ModifyPt(..)
        | Modification::ModifyPtLarge(..)
        | Modification::MultiplyPt { .. }
        | Modification::LoseAllAbilities
        | Modification::LoseNonManaAbilities
        | Modification::LoseCreatureTypes
        | Modification::LoseLandTypes
        | Modification::LoseAbility(_)
        | Modification::LoseKeywords(_)
        | Modification::LoseProtectionFrom(_)
        | Modification::LoseProtection
        | Modification::LoseBandsWithOther
        | Modification::LoseWard
        | Modification::LoseLandwalk
        | Modification::CantHaveKeywords(_)
        | Modification::SetColorWords(_)
        | Modification::AddColorWords(_)
        | Modification::Chosen { .. }
        | Modification::SwitchPt
        | Modification::AddProtection(_)
        | Modification::GrantEscape
        | Modification::SnowLandwalkOfChosenType
        | Modification::HexproofFromChosenColor
        | Modification::ColorOfManaProduced
        | Modification::GrantRetrace
        | Modification::GrantJumpStart
        | Modification::GrantEscapeFor(_)
        | Modification::GrantEscapeAt { .. }
        | Modification::GrantBeamMeUp { .. }
        | Modification::GrantMiracle(_)
        | Modification::GrantMiracleReduced(_)
        | Modification::GrantDredge(_)
        | Modification::GrantMayhem
        | Modification::AddEveryBasicLandType
        | Modification::AddEveryNonbasicLandType
        | Modification::AddEveryLandType
        | Modification::GrantFlashback { .. }
        | Modification::GrantToCards(_)
        | Modification::GrantEncoreForManaValue
        | Modification::SetName(_)
        | Modification::AllNames(_)
        | Modification::CopyEntryChoice
        | Modification::FullTextOfGraveyardTop { .. }
        | Modification::ReadColorWordsAsChosen
        | Modification::ControlBy(_)
        | Modification::ControlledByMonarch
        | Modification::AddEveryCreatureType
        | Modification::GrantOthers
        | Modification::Lend(_) => {
            unreachable!("the layers read the amounts of a part that has some")
        }
    })
}
