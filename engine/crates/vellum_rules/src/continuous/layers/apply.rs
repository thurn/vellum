//! What one continuous effect does as its layer applies: the change it makes to each
//! permanent it applies to. Which permanents those are is in [`members`], and what the
//! effect reads of the layers before it is in [`reads`].
//!
//! Implements: CR 205.1a, CR 305.7, CR 613.4

mod amounts;
mod bands;
mod borrowed;
mod counters;
mod filtering;
mod hone;
mod host_quality;
mod land_types;
mod landwalk;
mod members;
mod nonmana;
mod positions;
mod reads;
mod symbols;

use vellum_kernel::derive::Rederive;
use vellum_kernel::protection::{Protections, is_on_the_face};
use vellum_kernel::static_ability;

use vellum_card::{AbilityIx, Modification, Words};

use crate::bitboard::Bitboard;
use crate::card::{Colors, Keywords, Types};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{AbilityMask, Derived, GrantRow, GrantSource, LayerChange};
use crate::table::{Capability, GameTable};
use amounts::defined;
pub(in crate::continuous) use borrowed::asked_of;
use borrowed::borrow_keywords;
pub(super) use borrowed::borrows_protection;
pub(super) use counters::counters;
use positions::Positions;

pub(crate) use filtering::filter_reads;
pub(super) use members::{
    holds_after_layers, holds_for_player, holds_from_base, members_for_player, static_members,
};
pub(super) use reads::{amount_reads, existence_reads};

/// Who reads a static ability as its layer applies: the controller of its permanent as the
/// layers so far left it ("you", see [CR 109.5]: "For a static ability, this is the current
/// controller of the object it's on"), and the text changes its color words and subtypes are
/// read through ([`vellum_kernel::State::words_of`]), and its battlefield or emblem index.
///
/// [CR 109.5]: https://yawgatog.com/resources/magic-rules/#R1095
#[derive(Clone, Copy)]
pub(super) struct Reader {
    pub(super) you: Seat,
    pub(super) words: Words,
    pub(super) at: Option<usize>,
    pub(super) emblem: Option<u8>,
}

/// Applies `change` to each permanent in `members`, in battlefield order. One change to
/// each member commutes with the others, so the order is nothing to the results.
///
/// `by` reads the static ability the change is part of, for an amount the change reads ([`LayerChange::Read`]):
/// read once, unless it is the mana value or the creature types of each permanent it changes
/// ([`static_ability::reads_each`]). `granter` is where the effect comes from, which a
/// change that grants an ability records in its row of the table of grants ([`grant`]).
///
/// [`Full`] if a removal of abilities had no place in a member's mask, or a grant no place
/// in the table of grants.
pub(super) fn apply_to_members<L: Layout>(
    s: &mut Rederive<'_, L>,
    t: &GameTable,
    members: Bitboard<L::Slot>,
    source: L::Card,
    change: LayerChange<L>,
    by: Option<Reader>,
    granter: Option<GrantSource<L>>,
) -> Result<(), Full> {
    if members.is_empty() {
        return Ok(());
    }
    if let LayerChange::Grant(index, _) | LayerChange::GrantAbout { grant: index, .. } = change {
        let row = GrantRow {
            card: source,
            grant: index,
            source: granter.expect("a grant has an effect that supplied it"),
        };
        return grant(s, members, row);
    }
    if let LayerChange::Protect { number, .. } | LayerChange::ProtectChosen { number, .. } = change
    {
        let giver = granter.expect("protection has an effect that gives it");
        return grant(
            s,
            members,
            vellum_kernel::protection::row(t, source, number, giver),
        );
    }
    if let LayerChange::LoseProtectionFrom(colors) = change {
        return lose_protection_from(s, t, members, colors, (source, granter));
    }
    if let Some(row) = super::granted::lent_row(t, source, change, granter) {
        return grant(s, members, row);
    }
    if let Some(from) = borrows_protection(t, source, change) {
        return borrowed::protect(s, t, members, from, by);
    }
    if matches!(
        change,
        LayerChange::Read {
            layer: vellum_card::Layer::Type,
            ..
        }
    ) {
        return borrowed::creature_types(s, t, members, by);
    }
    let each = reads_each::<L>(t, source, change);
    let change = settle(s, t, source, change, by)?;
    let mut applied = Ok(());
    for_each_member(s, members, |s, i| {
        let change = if each {
            read(s, t, source, change, by, Some(s.battlefield()[i]))?
        } else {
            change
        };
        applied = applied.and(apply(s, t, i, change));
        Ok(())
    })?;
    applied
}

/// Calls `f` with the battlefield position of each permanent in `members`, in battlefield
/// order, until it fails. The positions come from each member's own record of its place
/// ([`vellum_kernel::State::battlefield_position`]), so a change that reaches a few of many
/// permanents tests only those. A battlefield of more permanents than [`Positions`] holds
/// is searched position by position instead.
fn for_each_member<L: Layout>(
    s: &mut Rederive<'_, L>,
    members: Bitboard<L::Slot>,
    mut f: impl FnMut(&mut Rederive<'_, L>, usize) -> Result<(), Full>,
) -> Result<(), Full> {
    if s.battlefield().len() > Positions::MAX {
        for i in 0..s.battlefield().len() {
            if members.contains(s.battlefield()[i]) {
                f(s, i)?;
            }
        }
        return Ok(());
    }
    // Setting a bit per member gives the same mask in any order.
    let positions = members.fold(Positions::default(), |mut positions, slot| {
        if let Some(i) = s.battlefield_position(slot) {
            positions.insert(i);
        }
        positions
    });
    for i in positions {
        f(s, i)?;
    }
    Ok(())
}

/// Adds `row` to the table of grants, for an effect that grants an ability as its layer 6
/// change applies, and gives its bit to each permanent in `members` (see [CR 613.1f]):
/// "Layer 6: Ability-adding effects, keyword counters, ability-removing effects, and effects
/// that say an object can't have an ability are applied." The rows are written in the order
/// the changes apply, so an effect that removes abilities later clears the bits of those
/// before it and none after. [`Full`] if the table has no place for the row.
///
/// Out of line: only a game with a card that grants an ability comes here.
///
/// [CR 613.1f]: https://yawgatog.com/resources/magic-rules/#R6131f
#[inline(never)]
fn grant<L: Layout>(
    s: &mut Rederive<'_, L>,
    members: Bitboard<L::Slot>,
    row: GrantRow<L>,
) -> Result<(), Full> {
    let k = s.add_grant(row)?;
    for_each_member(s, members, |s, i| {
        let d = &mut s.results()[i];
        // `add_grant` gives no place past the mask's width.
        d.granted = d.granted.with_row(k).ok_or(Full::here())?;
        Ok(())
    })
}

/// Whether `change` is a part of a static ability whose amounts read each permanent it
/// changes ([`static_ability::reads_each`]).
fn reads_each<L: Layout>(t: &GameTable, source: L::Card, change: LayerChange<L>) -> bool {
    let LayerChange::Read {
        face,
        ability,
        part,
        ..
    } = change
    else {
        return false;
    };
    super::granted::read_by::<L>(t, source, face, ability)
        .layer()
        .is_some_and(|spec| static_ability::reads_each(spec, part))
}

/// `change` with any amount it reads ([`LayerChange::Read`]) read now by `by`, which reads
/// the static ability the change is part of: what it does to each permanent it applies to.
pub(super) fn settle<L: Layout>(
    s: &Rederive<'_, L>,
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
        LayerChange::Read { .. } => read(s, t, source, change, by, None),
        // A static ability's "you control" names its permanent's controller as layer 2 has
        // it so far ([CR 613.1b]): "Layer 2: Control-changing effects are applied." So
        // whoever gains control of Control Magic gains control of the creature it enchants.
        //
        // [CR 613.1b]: https://yawgatog.com/resources/magic-rules/#R6131b
        // "The monarch controls enchanted creature" keeps the player it was listed with.
        LayerChange::Control(listed) if let Some(by) = by => Ok(LayerChange::Control(
            super::listing::controller::<L>(t, source, listed, by.you),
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
/// ([`static_ability::reads_each`]): a characteristic-defining power ([CR 613.4a]): "Layer 7a: Effects from
/// characteristic-defining abilities that define power and/or toughness are applied", or a
/// base power and toughness ([CR 613.4b]): "Layer 7b: Effects that set power and/or
/// toughness to a specific number or value are applied." The layers before are done for
/// every permanent by now, so a count sees each one's final types and controller.
///
/// [CR 613.4a]: https://yawgatog.com/resources/magic-rules/#R6134a
/// [CR 613.4b]: https://yawgatog.com/resources/magic-rules/#R6134b
#[inline(never)]
#[allow(clippy::too_many_lines, reason = "one arm per modification")]
fn read<L: Layout>(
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
    let said_by = super::granted::read_by::<L>(t, source, face, ability);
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
        Modification::BorrowProtection(_) | Modification::CopyCreatureTypesFrom(_) => {
            unreachable!("`borrowed` applies what an ability takes from cards in exile")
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

/// Applies one change to the permanent at battlefield index `i`. [`Full`] if it removes an
/// ability the permanent's mask has no place for ([`AbilityMask`]): all the abilities of a
/// face with more than the mask is wide, or one past its width.
#[allow(
    clippy::disallowed_methods,
    reason = "the layers read a permanent's printed face up, by each ability's place on it"
)]
pub(super) fn apply<L: Layout>(
    s: &mut Rederive<'_, L>,
    t: &GameTable,
    i: usize,
    change: LayerChange<L>,
) -> Result<(), Full> {
    match change {
        LayerChange::LoseAllAbilities | LayerChange::SetLandTypes(_)
            if s.definition(s.battlefield()[i]).face(t).abilities.len() > L::AbilityMask::WIDTH =>
        {
            return Err(Full::here());
        }
        LayerChange::LoseAbility(ability) => {
            let d = &mut s.results()[i];
            d.lost = d.lost.with(ability).ok_or(Full::here())?;
            return Ok(());
        }
        LayerChange::LoseNonManaAbilities => return nonmana::lose(s, t, i),
        LayerChange::LoseProtection => return lose_protection(s, t, i),
        LayerChange::LoseWard => return lose_ward(s, t, i),
        LayerChange::LoseLandwalk => return landwalk::lose(s, t, i),
        LayerChange::LoseBandsWithOther => return bands::lose(s, t, i),
        LayerChange::LoseKeywords(k) | LayerChange::ForbidKeywords(k)
            if k.contains(Keywords::BANDING) && t.can(Capability::Banding) =>
        {
            bands::lose(s, t, i)?;
        }
        LayerChange::Control(_)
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
        | LayerChange::LoseLandTypes
        | LayerChange::LoseKeywords(_)
        | LayerChange::LoseProtectionFrom(_)
        | LayerChange::ForbidKeywords(_)
        | LayerChange::DefinedPower(_)
        | LayerChange::DefinedToughness(_)
        | LayerChange::SetBasePt(..)
        | LayerChange::SetBasePower(_)
        | LayerChange::SetBaseToughness(_)
        | LayerChange::ModifyPt(..)
        | LayerChange::SwitchPt
        | LayerChange::Read { .. }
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
        | LayerChange::Lend { .. } => {}
    }
    modify(t, s.results(), i, change)
}

/// Removes every protection ability the permanent at `i` has now (see [CR 613.1f]): its
/// color and type bits, any row of the table of grants that gives protection, and any
/// printed static ability on its face that gives protection to it. Protection granted with a
/// later timestamp stays (see [CR 613.7]).
///
/// [CR 613.1f]: https://yawgatog.com/resources/magic-rules/#R6131f
/// [CR 613.7]: https://yawgatog.com/resources/magic-rules/#R6137
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "the layers read a permanent's printed face up, by each ability's place on it"
)]
fn lose_protection<L: Layout>(
    s: &mut Rederive<'_, L>,
    t: &GameTable,
    i: usize,
) -> Result<(), Full> {
    let slot = s.battlefield()[i];
    let mut granted = s.rows()[i].granted;
    let mut bits = granted;
    while !bits.is_empty() {
        let k = bits.lowest();
        bits = bits.without_lowest();
        if s.grant_rows()
            .get(k)
            .is_some_and(|row| row.protection().is_some())
        {
            granted = granted.without_row(k);
        }
    }
    let mut lost = s.rows()[i].lost;
    let face = s.definition(slot).face(t);
    for (idx, ability) in face.abilities.iter().enumerate() {
        let is_printed_protection = ability.layer().is_some_and(|spec| {
            is_on_the_face(spec)
                && !spec.modifications.is_empty()
                && spec
                    .modifications
                    .iter()
                    .all(|m| matches!(m, Modification::AddProtection(_)))
        });
        if is_printed_protection {
            let ix = AbilityIx::new(u8::try_from(idx).map_err(|_| Full::here())?);
            lost = lost.with(ix).ok_or(Full::here())?;
        }
    }
    let d = &mut s.results()[i];
    d.protection = Protections::NONE;
    d.granted = granted;
    d.lost = lost;
    Ok(())
}

/// Removes protection from `colors` from each permanent in `members`, for an effect of the card and
/// source `by`, and leaves them every other protection (see [CR 702.16g]): "it behaves as two separate
/// protection abilities." Where a permanent has protection from colors that the bits of
/// [`Protections`] can't say, a row of the table of grants says which it lost, for the protections
/// that applied before it (see [CR 613.7]).
///
/// [CR 613.7]: https://yawgatog.com/resources/magic-rules/#R6137
/// [CR 702.16g]: https://yawgatog.com/resources/magic-rules/#R70216g
#[cold]
#[inline(never)]
fn lose_protection_from<L: Layout>(
    s: &mut Rederive<'_, L>,
    t: &GameTable,
    members: Bitboard<L::Slot>,
    colors: Colors,
    (card, by): (L::Card, Option<GrantSource<L>>),
) -> Result<(), Full> {
    let mut by_row = Bitboard::EMPTY;
    for_each_member(s, members, |s, i| {
        let slot = s.battlefield()[i];
        if t.can(Capability::ClassProtection)
            && s.protects_from_colors_by_row(t, slot, s.rows()[i].granted)
        {
            by_row.insert(slot);
        }
        let d = &mut s.results()[i];
        d.protection = d.protection.without_colors(colors);
        Ok(())
    })?;
    if by_row.is_empty() {
        return Ok(());
    }
    let by = by.expect("a loss of protection has an effect that says it");
    grant(s, by_row, vellum_kernel::protection::loss_row(card, by))
}

/// Removes every ward ability the permanent at `i` has now (see [CR 613.1f]): printed ward
/// abilities on its face and any row of the table of grants that grants ward. Ward granted
/// with a later timestamp stays (see [CR 613.7]).
///
/// [CR 613.1f]: https://yawgatog.com/resources/magic-rules/#R6131f
/// [CR 613.7]: https://yawgatog.com/resources/magic-rules/#R6137
#[cold]
#[inline(never)]
#[allow(
    clippy::disallowed_methods,
    reason = "the layers read a permanent's printed face up, by each ability's place on it"
)]
fn lose_ward<L: Layout>(s: &mut Rederive<'_, L>, t: &GameTable, i: usize) -> Result<(), Full> {
    let slot = s.battlefield()[i];
    let mut granted = s.rows()[i].granted;
    let mut bits = granted;
    while !bits.is_empty() {
        let k = bits.lowest();
        bits = bits.without_lowest();
        if s.grant_rows()
            .get(k)
            .and_then(|row| row.ability(t))
            .is_some_and(|ability| ability.ward_cost().is_some())
        {
            granted = granted.without_row(k);
        }
    }
    let mut lost = s.rows()[i].lost;
    let face = s.definition(slot).face(t);
    for (idx, ability) in face.abilities.iter().enumerate() {
        if ability.ward_cost().is_some() {
            let ix = AbilityIx::new(u8::try_from(idx).map_err(|_| Full::here())?);
            lost = lost.with(ix).ok_or(Full::here())?;
        }
    }
    let d = &mut s.results()[i];
    d.granted = granted;
    d.lost = lost;
    Ok(())
}

/// Applies one change that reads nothing but the permanent it changes to the permanent at
/// battlefield index `i`.
///
/// Out of line, as it was before it was generic over the layout: most recomputes apply
/// nothing, and inlined into the recompute it costs the rollout benchmark 0.07% of its
/// instructions.
#[inline(never)]
#[allow(clippy::too_many_lines, reason = "one arm per change")]
fn modify<L: Layout>(
    t: &GameTable,
    derived: &mut [Derived<L>],
    i: usize,
    change: LayerChange<L>,
) -> Result<(), Full> {
    let d = &mut derived[i];
    match change {
        // CR 613.1b: "Layer 2: Control-changing effects are applied."
        LayerChange::Control(player) => d.controller = player,
        // CR 613.1d: "Layer 4: Type-changing effects are applied. These include effects that
        // change an object's card type, subtype, and/or supertype."
        LayerChange::AddTypes(types) => d.types = d.types.union(types),
        LayerChange::AddSupertypes(set) => d.supertypes = d.supertypes.union(set),
        LayerChange::RemoveSupertypes(set) => d.supertypes = d.supertypes.minus(set),
        // CR 205.1a: "Some effects set an object's card type. In most such cases, the new
        // card type(s) replaces any existing card types. ... If an object's card type is
        // removed, the subtypes correlated with that card type will remain if they are also
        // the subtypes of a card type the object currently has; otherwise, they are also
        // removed".
        LayerChange::RemoveTypes(types) => {
            d.types = d.types.minus(types);
            d.subtypes = d.subtypes.of_types(t.subtypes(), d.types);
        }
        LayerChange::RemoveSubtype(subtype) => {
            d.subtypes = d.subtypes.without(t.subtypes(), subtype);
        }
        LayerChange::SetTypes(types) => {
            d.types = types;
            d.subtypes = d.subtypes.of_types(t.subtypes(), types);
        }
        // CR 305.7: "If a land gains one or more land types in addition to its own, it keeps
        // its land types and rules text, and it gains the new land types and mana
        // abilities." A basic land type it already has gives it nothing more.
        LayerChange::AddSubtype(subtype) => land_types::add_subtype(t, d, subtype),
        // The same for all five together. see CR 205.3d: "An object can’t gain a subtype that
        // doesn’t correspond to one of that object’s types."
        LayerChange::AddEveryBasicLandType => land_types::add_every_basic(t, d),
        // see CR 205.3d, see CR 205.3i: every nonbasic land type on a land, with no mana
        // abilities (see CR 305.6).
        LayerChange::AddEveryNonbasicLandType => {
            if d.types.intersects(Types::LAND) {
                d.subtypes = d.subtypes.with_every_nonbasic_land_type();
            }
        }
        // CR 305.7, as for `AddSubtype` above: the land keeps its own types, and of those it
        // gains, the basic ones bring their mana abilities.
        LayerChange::AddEveryLandType => land_types::add_every(t, d),
        // see CR 205.3d: "An object can’t gain a subtype that doesn’t correspond to one of that
        // object’s types." A creature or kindred gains every creature type, as changeling
        // gives a card (see CR 702.73a): "“Changeling” means “This object is every creature
        // type.”"
        LayerChange::AddEveryCreatureType => {
            if d.types.intersects(Types::CREATURE.union(Types::KINDRED)) {
                d.subtypes = d.subtypes.with_every_creature_type();
            }
        }
        // CR 205.1a: "when an effect sets one or more of an object's subtypes, the new
        // subtype(s) replaces any existing subtypes from the appropriate set (creature types,
        // land types, artifact types, enchantment types, planeswalker types, or spell types)."
        LayerChange::SetSubtype(subtype) => {
            let kept = d.subtypes.without_types(t.subtypes(), subtype.card_type());
            d.subtypes = kept.with(t.subtypes(), subtype);
        }
        // CR 613.1d: "Layer 4: Type-changing effects are applied." The creature types go,
        // changeling's too if this has the later timestamp, and the other subtypes stay. The same
        // (CR 205.1a) for a new creature type that no card of the game names, which the set has
        // no place for.
        LayerChange::LoseCreatureTypes => {
            d.subtypes = d.subtypes.without_types(t.subtypes(), Types::CREATURE);
        }
        // CR 305.7: "If an effect sets a land's subtype to one or more of the basic land
        // types, the land no longer has its old land type. It loses all abilities generated
        // from its rules text, its old land types, and any copiable effects affecting that
        // land, and it gains the appropriate mana ability for each new basic land type." Its
        // other subtypes, a land creature's creature types, stay. In layer 4 no effect has
        // granted it anything yet, so all it has is its rules text's and what a copy effect's
        // exception gave it in layer 1, kept with the granted ones (`State::copy_grants`).
        LayerChange::SetLandTypes(types) => {
            d.granted = L::AbilityMask::default();
            let mut subtypes = d
                .subtypes
                .of_types(t.subtypes(), d.types.minus(Types::LAND));
            for subtype in types.subtypes() {
                subtypes = subtypes.with(t.subtypes(), subtype);
            }
            d.subtypes = subtypes;
            d.lost = L::AbilityMask::ALL;
            d.keywords = types.mana();
        }
        // CR 613.1d: "Layer 4: Type-changing effects are applied." The land types go, and with a
        // basic one the mana ability it gave (see CR 305.6). The abilities of the rules text
        // stay until layer 6, so what they do in this layer still applies.
        LayerChange::LoseLandTypes => {
            d.subtypes = d.subtypes.without_types(t.subtypes(), Types::LAND);
            d.keywords = d.keywords.minus(Keywords::INTRINSIC_MANA);
        }
        // CR 613.1f: "Layer 6: Ability-adding effects, keyword counters, ability-removing
        // effects, and effects that say an object can't have an ability are applied."
        LayerChange::AddKeywords(k) => d.keywords = d.keywords.union(k),
        LayerChange::AddProtection(from) => d.protection = d.protection.union(from),
        // Escape (see CR 702.138a), retrace, jump-start, mayhem and flashback work only from a
        // graveyard.
        LayerChange::GrantEscape
        | LayerChange::GrantRetrace
        | LayerChange::GrantJumpStart
        | LayerChange::GrantBeamMeUp
        | LayerChange::GrantMiracle
        | LayerChange::GrantDredge
        | LayerChange::GrantMayhem
        | LayerChange::GrantFlashback
        | LayerChange::GrantToCards | LayerChange::GrantEncoreForManaValue
        // A name is read of the effect as it is asked for (see CR 612.8).
        | LayerChange::SetName(_) => {}
        LayerChange::Grant(..)
        | LayerChange::GrantAbout { .. }
        | LayerChange::LoseProtectionFrom(_)
        | LayerChange::Lend { .. }
        | LayerChange::LendCard { .. }
        | LayerChange::ProtectChosen { .. }
        | LayerChange::Protect { .. } => {
            unreachable!("applied by `apply_to_members`")
        }
        // CR 613.1e: "Layer 5: Color-changing effects are applied."
        LayerChange::SetColors(colors) => d.colors = colors,
        LayerChange::AddColors(colors) => d.colors = d.colors.union(colors),
        // CR 613.1f: an ability-removing effect removes the abilities it has now: its
        // face's and those granted by effects applied before it in timestamp order. An
        // effect applied after it still adds its own.
        LayerChange::LoseAllAbilities => {
            d.lost = L::AbilityMask::ALL;
            d.keywords = Keywords::NONE;
            d.protection = Protections::NONE;
            d.granted = L::AbilityMask::default();
        }
        LayerChange::LoseAbility(_)
        | LayerChange::LoseNonManaAbilities
        | LayerChange::LoseProtection
        | LayerChange::LoseBandsWithOther
        | LayerChange::LoseWard
        | LayerChange::LoseLandwalk => unreachable!("applied by `apply`"),
        // CR 613.1f: "Layer 6: ... ability-removing effects, and effects that say an object
        // can't have an ability are applied." Losing hexproof loses every "hexproof from"
        // too (see CR 702.11e). The key puts a "can't have or gain" after every grant
        // ([`super::Apply::key`]), so it removes what any grant gave, a keyword counter's too.
        LayerChange::LoseKeywords(k) | LayerChange::ForbidKeywords(k) => {
            d.keywords = d.keywords.minus(k.removed());
        }
        // CR 613.4a: "Layer 7a: Effects from characteristic-defining abilities that define
        // power and/or toughness are applied."
        LayerChange::DefinedPower(power) | LayerChange::SetBasePower(power) => d.power = power,
        // The same for the toughness alone: the power keeps its value.
        LayerChange::DefinedToughness(toughness) | LayerChange::SetBaseToughness(toughness) => {
            d.toughness = toughness;
        }
        // The same in layer 7a, and CR 613.4b: "Layer 7b: Effects that set power and/or
        // toughness to a specific number or value are applied."
        LayerChange::DefinedPt(power, toughness) | LayerChange::SetBasePt(power, toughness) => {
            d.power = power;
            d.toughness = toughness;
        }
        LayerChange::ModifyPt(p, t) => {
            use vellum_kernel::Number as _;
            d.power = d.power.checked_add(p).ok_or(Full::here())?;
            d.toughness = d.toughness.checked_add(t).ok_or(Full::here())?;
        }
        // CR 613.4d: "Layer 7d: Effects that switch a creature's power and toughness are
        // applied."
        LayerChange::SwitchPt => {
            let (power, toughness) = (d.power, d.toughness);
            d.power = toughness;
            d.toughness = power;
        }
        LayerChange::Read { .. } => unreachable!("settled by `apply_to_members`"),
    }
    Ok(())
}
