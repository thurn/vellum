//! Which memos of one object replace each other, what each must hold, and a memo written in
//! another layout.
//!
//! Implements: none. Compares and carries over what the store holds.

use super::{Layout, Memo, ObjectMarks, Zone};
use crate::chosen::ChosenValue;
use crate::layout::Number;
use crate::relayout::{number, slot};
use vellum_card::ChosenKind;

impl<L: Layout> Memo<L> {
    /// Whether it says something, and of an exiler that is where such a memo needs it:
    /// what the store's invariant holds each memo to, given the zone of the object in a
    /// slot.
    pub(super) fn holds(self, zone: impl Fn(L::Slot) -> Zone) -> bool {
        match self {
            Memo::Resolutions(_,x) | Memo::X(x)
            | Memo::ManaSpent(x)
            | Memo::ColorSpent(_, x)
            | Memo::NotedManaOf(_, x)
            | Memo::ManaSpentFrom(_, x)
            | Memo::NumberForSpell(x)
            | Memo::ConvokedBy(x)
            | Memo::EmergeToughness(x)
            | Memo::DamageTaken(x)
            | Memo::Attacks(_, x)
            | Memo::AmountAsCast(_, x)
            | Memo::Kicked(x)
            | Memo::Devoured(x)
            | Memo::DevouredMatching(x)
            | Memo::Mutated(x)
            | Memo::PaidCounters(_, x)
            | Memo::CountersLeaving(_, x)
            | Memo::NotedCounters(_, x)
            | Memo::TimesPaid(_, x)
            | Memo::GrantedReplicate(x, _)
            | Memo::GrantedReplicateCost(_, x) => !x.is_zero(),
            Memo::ClassLevel(level) => level > 1,
            Memo::HeldAsCast(held) => held != 0,
            Memo::PhyrexianLife(symbols) | Memo::GrantedReplicateLife(symbols) => symbols != 0,
            Memo::AddedParts(count) => count != 0,
            Memo::CastOrdinal(in_turn, by_caster) => !in_turn.is_zero() && !by_caster.is_zero(),
            Memo::CastRank(first, second) => !first.is_zero() || !second.is_zero(),
            Memo::FirstEntry(_, kinds)
            | Memo::FirstEntryLastTurn(_, kinds)
            | Memo::CrewedByKinds(kinds) => !kinds.is_zero(),
            Memo::Paid(paid) => !paid.is_empty(),
            Memo::Marks(marks) => !marks.is_empty(),
            Memo::Modes(picks) => !picks.is_empty(),
            Memo::DelvedKeywords(packed) | Memo::DelvedHexproof(packed) => packed != [0; 2],
            // Some color, and only the five.
            Memo::ColorsSpent(colors) => colors != 0 && colors < 1 << 5,
            Memo::RecentAttacks(_, attacked) => !attacked.is_empty(),
            Memo::TurnsAttacked(_, turns) => !turns.is_empty(),
            Memo::Chosen(value) => value.holds(),
            // A card exiled with an object stays exiled with it, and a permanent put onto the
            // battlefield with one stays linked to it, after the object has left its zone or,
            // as a token, ceased to exist: an ability of it may still be on the stack
            // (see CR 113.7a).
            Memo::ExiledWith(_)
            | Memo::LastChosenBy(_)
            | Memo::ExiledFor(_)
            // An encoded card stays in exile, encoded on nothing, once its creature has left.
            | Memo::EncodedOn(_)
            | Memo::ExiledCombatCast(_)
            // Holds whatever kinds of spell it was the first of, even none.
            | Memo::CastThisTurn(..)
            | Memo::Haunts(_)
            | Memo::PutOntoBattlefieldWith(_)
            | Memo::AssimilatedWith(_)
            | Memo::CounterPutBy(_)
            | Memo::Convoked(_)
            | Memo::ChosenAsEntered(_)
            | Memo::WasAttachedTo(_)
            | Memo::CrewedBy(_)
            | Memo::SacrificedWith(_)
            | Memo::BuriedWith(_)
            | Memo::ExiledFaceDownWith(_)
            | Memo::Mounted(_)
            | Memo::Crewed(_)
            | Memo::TappedToPayFor(_)
            | Memo::DamagedBy(_)
            | Memo::DiedDamagedBy(_)
            | Memo::DamagedThisGameBy(_)
            | Memo::PhasedOutWith(_)
            | Memo::SoleTarget(_)
            | Memo::ResolvingTarget(_)
            | Memo::EmblemOf(_)
            | Memo::ReturnSource(_)
            | Memo::ExileOfferedBy(_)
            | Memo::ExilesAsResolves(_)
            | Memo::ConvokerLeft(_)
            | Memo::WasBlocking(_)
            | Memo::BlockedEarlierBy(_)
            | Memo::InBlockThisTurnWith(_)
            | Memo::WasBlockedBy(_)
            | Memo::Really(_)
            | Memo::ShelvedUnder(_)
            | Memo::PhasedOutUnder(_)
            | Memo::ControlledBy(_)
            | Memo::OwesSacrifice(..)
            | Memo::PutOntoBattlefieldBy(_)
            | Memo::Morphed
            | Memo::TurnsUpWhenUsed
            | Memo::CombatDamagedCreature
            | Memo::DamagedAnotherCreature
            | Memo::Damaged
            | Memo::NoncombatDamaged
            | Memo::AbilityUsedThisTurn(_)
            | Memo::AbilityTriggered { .. }
            | Memo::SecretChoice { .. }
            | Memo::SecretOpponent { .. }
            | Memo::FaceUnderCopy(_)
            | Memo::NotedLife(_)
            | Memo::NotedCardName(_)
            | Memo::EntryLifePaid(_)
            | Memo::NotedType(_)
            | Memo::StoredDie(..)
            | Memo::NotedMana(_)
            | Memo::LinkedPlayer(_)
            | Memo::CastFromGraveyard(_)
            | Memo::Cast(_)
            | Memo::HadFlashback
            | Memo::Solved
            | Memo::Attraction(_)
            | Memo::Sector(_)
            | Memo::WorldRank(_)
            | Memo::Monstrous
            | Memo::AttackedBattle
            | Memo::DealtCombatDamage
            | Memo::LastDrawn
            | Memo::Drawn
            | Memo::CombatBand(_)
            | Memo::LeftRight(_)
            // The planeswalker may have left since: the creature then attacks nothing.
            | Memo::CostAttackedPlayer(_)
            | Memo::CostAttackedPlaneswalker(_)
            // A pairing ends when the link no longer names the creature in its slot, which its
            // reader tests.
            | Memo::PairedWith(_)
            | Memo::LastExiled(_)
            | Memo::PairedUnder(_)
            // The creator may have left, which the reader tests.
            | Memo::CreatedBy(_)
            | Memo::RingBearer(_)
            | Memo::Protector(_)
            | Memo::Manifested
            | Memo::CraftMaterial
            | Memo::ExiledByAbilityOf(_)
            | Memo::ExiledBeforeShuffle(_)
            | Memo::TurnedFaceDown
            | Memo::CastFrom(_)
            | Memo::EnteredFrom(_)
            | Memo::Spliced(_)
            | Memo::GiftTo(_)
            | Memo::AbilityUsedOnce(_)
            | Memo::ModeChosen { .. }
            | Memo::ModeChosenThisTurn { .. }
            | Memo::Holds(_)
            | Memo::DiscardedOn { .. }
            | Memo::LorePutBy(_)
            | Memo::TargetedBy(_)
            | Memo::LoyaltyExtra(_)
            | Memo::AlsoExertedBy(_)
            | Memo::Doors(_)
            | Memo::PutIntoGraveyardThisCombat
            | Memo::BlockedThisTurn
            | Memo::CameUnderControlThisTurn
            | Memo::DeclaredThisCombat
            | Memo::PutIntoGraveyardThisTurn(_)
            | Memo::SpellTakenFrom(_)
            | Memo::ExileOfferedTo(_)
            | Memo::ExiledBy(_)
            | Memo::MadeExiledBy(_)
            | Memo::ExilesInsteadFor(_)
            | Memo::AssistUndone(_)
            | Memo::AssistedBy(..)
            | Memo::ExiledThisTurnBy(_)
            | Memo::SurveilledBy(_)
            | Memo::MilledThisTurn
            | Memo::PhasesInTapped
            | Memo::PhasedOutUntilRoll(..)
            // The permanent's own object may have moved on or ceased to exist (a token); the
            // reader checks whether the link still matches the object in its slot.
            | Memo::LeftPileOf(_)
            | Memo::TributePaid => true,
            // The spell is on the stack while it is being cast, the only time the memo lives.
            Memo::ReducedWith(spell) => zone(spell.slot) == Zone::Stack,
            // Somebody knew the face-down card: at least its controller (see CR 708.5).
            Memo::FaceDownUnder(knew) | Memo::ExileViewers(knew) => !knew.is_empty(),
            Memo::CombatDamaged(players)
            | Memo::DamagedPlayers(players)
            | Memo::Met(players, _)
            | Memo::EnteredSinceTurnOf(players)
            | Memo::AttackedOrBlockedSinceUpkeep(players)
            | Memo::InBlockSinceUpkeep(players) => !players.is_empty(),
            // An object exiled "until" its exiler leaves returns as it leaves (see CR 610.3).
            // One phased out until then phases in as it leaves.
            Memo::ExiledUntil(by) | Memo::PhasedOutUntil(by) => {
                zone(by.slot) == Zone::Battlefield
            }
            // A card is part of a permanent only while it is on the battlefield.
            Memo::PartOf(of) => zone(of) == Zone::Battlefield,
            Memo::Prepared(copy) => {
                copy.is_none_or(|copy| matches!(zone(copy), Zone::Exile | Zone::Stack))
            }
        }
    }

    /// Whether an object in `zone` may remember it: one in [`Memo::zone`], and for the memo
    /// of a spell cast face down that turns face up as it is used, a spell on the stack too.
    /// A spell cast for its sneak cost remembers what the creature it returned was attacking,
    /// as a card in hand does for ninjutsu. A card in exile remembers that an effect gave it
    /// suspend, and the attacks of the creature it was exiled with. A spell remembers the creature
    /// type its caster chose for its targets, or the opponent who chose its mode, and one that is
    /// resolving its X. A card in hand or in a graveyard remembers the spell
    /// its owner will exile it for ([`vellum_card::CastingOption::ReducingExileFromHand`],
    /// [`vellum_card::CastingOption::ReducingExileFromGraveyard`]). An Aura card in a graveyard
    /// remembers the permanent it was put there with (see CR 400.7f). The permanent that a taken
    /// spell became remembers who cast the spell.
    #[inline]
    pub(crate) fn held_in(self, zone: Zone) -> bool {
        // An ability functions, and is used or triggers only so often, wherever its card
        // is: forecast's from a hand (see CR 702.57a), others from a graveyard or exile.
        zone == self.zone()
            || matches!(
                self,
                Memo::AbilityUsedThisTurn(_)
                    | Memo::AbilityUsedOnce(_)
                    | Memo::AbilityTriggered { .. }
            )
            || (matches!(
                self,
                Memo::TurnsUpWhenUsed
                    | Memo::X(_)
                    | Memo::ManaSpent(_)
                    | Memo::ColorSpent(_, _)
                    | Memo::ManaSpentFrom(_, _)
                    | Memo::NumberForSpell(_)
                    | Memo::ConvokedBy(_)
                    | Memo::EmergeToughness(_)
                    | Memo::DelvedKeywords(_)
                    | Memo::DelvedHexproof(_)
                    | Memo::Cast(_)
                    | Memo::CastFrom(_)
                    | Memo::HadFlashback
                    | Memo::HeldAsCast(_)
                    | Memo::EnteredFrom(_)
                    | Memo::Kicked(_)
                    | Memo::PaidCounters(..)
                    | Memo::TimesPaid(..)
                    | Memo::GiftTo(_)
                    | Memo::Chosen(ChosenValue::CreatureType(_) | ChosenValue::Player(_))
                    | Memo::CostAttackedPlayer(_)
                    | Memo::CostAttackedPlaneswalker(_)
            ) && zone == Zone::Stack)
            || (zone == Zone::Stack
                && matches!(self, Memo::Marks(marks) if ObjectMarks::SPELL_CASCADE.contains(marks)))
            || (zone == Zone::Command
                && matches!(
                    self,
                    Memo::CostAttackedPlayer(_)
                        | Memo::CostAttackedPlaneswalker(_)
                        | Memo::Chosen(_)
                ))
            // A card may be cast from any of these zones, and an undone cast puts it back there.
            || (matches!(self, Memo::AssistUndone(_))
                && !matches!(zone, Zone::Battlefield | Zone::Merged | Zone::Ante | Zone::Nowhere))
            || (matches!(zone, Zone::Hand | Zone::Graveyard)
                && matches!(self, Memo::ReducedWith(_)))
            || (zone == Zone::Graveyard
                && matches!(self, Memo::WasAttachedTo(_) | Memo::LeftPileOf(_)))
            || (zone == Zone::Battlefield && matches!(self, Memo::SpellTakenFrom(_)))
            || (zone == Zone::Exile
                && matches!(self, Memo::Marks(marks)
                    if ObjectMarks::SUSPEND
                        .union(ObjectMarks::RETURNS_TO_HAND)
                        .union(ObjectMarks::RETURNS_TO_GRAVEYARD)
                        .union(ObjectMarks::RETURNING)
                        .union(ObjectMarks::EXILED_LEAVING_STACK)
                        .contains(marks)))
            || (matches!(self, Memo::LorePutBy(_) | Memo::Attacks(..)) && zone == Zone::Exile)
            // A card that will go back on the stack as the spell it was.
            || (zone == Zone::Exile && self.is_choice_of_spell())
            // A card that is a copy of another spell than its own.
            || (zone == Zone::Stack && matches!(self, Memo::Really(_)))
            // A card in exile holds an effect until it is cast, and the spell while it is being cast.
            || (matches!(self, Memo::Holds(_)) && matches!(zone, Zone::Exile | Zone::Stack))
            // A card's back is its own in every zone.
            || (matches!(self, Memo::Attraction(_)) && zone != Zone::Nowhere)
            // A cost takes counters from a suspended card too, and from its source in any zone.
            || (matches!(self, Memo::CountersLeaving(..)) && zone != Zone::Nowhere)
            // A card discarded is wherever the discard put it.
            || matches!(self, Memo::Marks(marks)
                if marks.contains(ObjectMarks::DISCARDED_IN_CLEANUP))
    }

    /// Whether it says what was chosen, or what paid, as the spell that has it was cast, which a
    /// copy of the spell has too (see CR 707.10). What only a cast spell has, such as the mana spent
    /// on it, is none.
    pub(crate) fn is_choice_of_spell(self) -> bool {
        matches!(
            self,
            Memo::Modes(_)
                | Memo::Chosen(ChosenValue::CreatureType(_) | ChosenValue::Player(_))
                | Memo::Kicked(_)
                | Memo::TimesPaid(..)
                | Memo::PaidCounters(..)
                | Memo::Spliced(_)
                | Memo::GiftTo(_)
                | Memo::ConvokedBy(_)
                | Memo::ConvokerLeft(_)
                | Memo::EmergeToughness(_)
                | Memo::DelvedKeywords(_)
                | Memo::DelvedHexproof(_)
        )
    }

    /// Whether `other` duplicates this memo on the same object. A permanent can use
    /// several different abilities or convoke several different spells in a turn.
    #[inline]
    pub(super) fn same_variant(self, other: Memo<L>) -> bool {
        match (self, other) {
            // One effect may make several tokens for a card, each of which is linked to it. A
            // token that takes the abilities of the exiled cards is linked to them beside the
            // permanent whose cost exiled them.
            (Memo::ExiledFor(a), Memo::ExiledFor(b))
            | (Memo::ExiledWith(a), Memo::ExiledWith(b))
            // Two objects may each assimilate one permanent.
            | (Memo::AssimilatedWith(a), Memo::AssimilatedWith(b))
            // Two objects may each put a counter on one permanent.
            | (Memo::CounterPutBy(a), Memo::CounterPutBy(b))
            // Two objects may each have one spell exiled as it resolves.
            | (Memo::ExilesAsResolves(a), Memo::ExilesAsResolves(b))
            | (Memo::Convoked(a), Memo::Convoked(b))
            | (Memo::ConvokerLeft(a), Memo::ConvokerLeft(b))
            // The mana of two permanents may each offer to exile one spell.
            | (Memo::ExileOfferedBy(a), Memo::ExileOfferedBy(b))
            | (Memo::CrewedBy(a), Memo::CrewedBy(b))
            | (Memo::Mounted(a), Memo::Mounted(b))
            | (Memo::Crewed(a), Memo::Crewed(b))
            | (Memo::TappedToPayFor(a), Memo::TappedToPayFor(b))
            | (Memo::DamagedBy(a), Memo::DamagedBy(b))
            // A spell may have several targets.
            | (Memo::ResolvingTarget(a), Memo::ResolvingTarget(b))
            | (Memo::DiedDamagedBy(a), Memo::DiedDamagedBy(b))
            | (Memo::DamagedThisGameBy(a), Memo::DamagedThisGameBy(b))
            // Two objects may each have phased one permanent out.
            | (Memo::PhasedOutWith(a), Memo::PhasedOutWith(b))
            | (Memo::WasBlocking(a), Memo::WasBlocking(b))
            | (Memo::BlockedEarlierBy(a), Memo::BlockedEarlierBy(b))
            | (Memo::InBlockThisTurnWith(a), Memo::InBlockThisTurnWith(b))
            | (Memo::WasBlockedBy(a), Memo::WasBlockedBy(b))
            | (Memo::ChosenAsEntered(a), Memo::ChosenAsEntered(b))
            | (Memo::WasAttachedTo(a), Memo::WasAttachedTo(b)) => a == b,
            // One permanent may choose values of different kinds as it enters. Two players may each
            // choose a card name for it, and a trigger that resolves twice gives it two.
            (Memo::Chosen(a), Memo::Chosen(b)) => {
                // Each player chose a word, and a memo holds those who chose one.
                a.kind() == b.kind()
                    && (!matches!(a.kind(), ChosenKind::CardName | ChosenKind::WordOfEach)
                        || a.number() == b.number())
            }
            (Memo::ColorSpent(a, _), Memo::ColorSpent(b, _))
            | (Memo::NotedManaOf(a, _), Memo::NotedManaOf(b, _)) => a == b,
            (Memo::PaidCounters(a, _), Memo::PaidCounters(b, _))
            | (Memo::CountersLeaving(a, _), Memo::CountersLeaving(b, _))
            | (Memo::NotedCounters(a, _), Memo::NotedCounters(b, _)) => a == b,
            // Two enchantments that are different cards may each ask for a sacrifice.
            // The abilities of two cards may each have exiled one card with another object.
            (Memo::OwesSacrifice(a, _), Memo::OwesSacrifice(b, _))
            | (Memo::ExiledByAbilityOf(a), Memo::ExiledByAbilityOf(b))
            | (Memo::ExiledBeforeShuffle(a), Memo::ExiledBeforeShuffle(b)) => a == b,
            (Memo::LorePutBy(a), Memo::LorePutBy(b))
            | (Memo::RecentAttacks(a, _), Memo::RecentAttacks(b, _))
            | (Memo::TurnsAttacked(a, _), Memo::TurnsAttacked(b, _))
            | (Memo::AlsoExertedBy(a), Memo::AlsoExertedBy(b))
            | (Memo::TargetedBy(a), Memo::TargetedBy(b)) => a == b,
            (Memo::ManaSpentFrom(a, _), Memo::ManaSpentFrom(b, _))
            | (Memo::Resolutions(a, _), Memo::Resolutions(b, _))
            | (Memo::AmountAsCast(a, _), Memo::AmountAsCast(b, _))
            | (Memo::TimesPaid(a, _), Memo::TimesPaid(b, _))
            | (Memo::Met(_, a), Memo::Met(_, b)) => a == b,
            (Memo::CastFromGraveyard(a), Memo::CastFromGraveyard(b)) => a == b,
            // A boast ability used twice in a turn has a memo for each use.
            // Several cards may be spliced onto one spell, two copies of one card among them
            // (see CR 702.47b: "You can't splice any one card onto the same spell more than
            // once", which says nothing of another card with the same name).
            // An ability has one memo for each time it triggered this turn.
            // A spell may be taken several times, and each taking is remembered in turn.
            (Memo::Spliced(_), Memo::Spliced(_))
            | (Memo::AbilityUsedThisTurn(_), Memo::AbilityUsedThisTurn(_))
            // So has each use of a power-up ability that an effect lets be activated again.
            | (Memo::AbilityUsedOnce(_), Memo::AbilityUsedOnce(_))
            | (Memo::AbilityTriggered { .. }, Memo::AbilityTriggered { .. })
            | (Memo::SpellTakenFrom(_), Memo::SpellTakenFrom(_))
            // A permanent has one memo for each extra loyalty activation.
            | (Memo::LoyaltyExtra(_), Memo::LoyaltyExtra(_))
            // Each granted replicate instance triggers separately (see CR 702.56b).
            | (Memo::GrantedReplicate(..), Memo::GrantedReplicate(..))
            // Each stored result is a die of its own, though another may show the same number.
            | (Memo::StoredDie(..), Memo::StoredDie(..)) => false,
            // The payments of one written replicate cost are counted together.
            (Memo::GrantedReplicateCost(a, _), Memo::GrantedReplicateCost(b, _)) => a == b,
            // Each division of creatures into piles labels an object by itself.
            (Memo::LeftRight(a), Memo::LeftRight(b)) => a.replaces(b),
            // A source may hold several effects, one memo for each timestamp.
            (Memo::Holds(a), Memo::Holds(b)) => a == b,
            // An object may have had several modes chosen, one memo for each.
            (Memo::ModeChosen { .. }, Memo::ModeChosen { .. })
            | (Memo::ModeChosenThisTurn { .. }, Memo::ModeChosenThisTurn { .. })
                => self == other,
            // Each creature type noted is a memo of its own, and so is each one that no card of the
            // game names, which all have one number.
            (Memo::NotedType(a), Memo::NotedType(b)) => a == b && a != crate::chosen::ANOTHER,
            // A card remembers one thing its cost's creature attacked, a player or a
            // planeswalker.
            (
                Memo::CostAttackedPlayer(_) | Memo::CostAttackedPlaneswalker(_),
                Memo::CostAttackedPlayer(_) | Memo::CostAttackedPlaneswalker(_),
            ) => true,
            _ => std::mem::discriminant(&self) == std::mem::discriminant(&other),
        }
    }

    /// The memo in layout `M`: a slot it names at the same number.
    pub(super) fn relayout<M: Layout>(self) -> Memo<M> {
        match self {
            Memo::Paid(paid) => Memo::Paid(paid),
            Memo::X(x) => Memo::X(number(x)),
            Memo::ExiledWith(link) => Memo::ExiledWith(link.relayout()),
            Memo::LastChosenBy(link) => Memo::LastChosenBy(link.relayout()),
            Memo::ExiledFor(link) => Memo::ExiledFor(link.relayout()),
            Memo::EncodedOn(link) => Memo::EncodedOn(link.relayout()),
            Memo::ExiledCombatCast(link) => Memo::ExiledCombatCast(link.relayout()),
            Memo::Haunts(link) => Memo::Haunts(link.relayout()),
            Memo::ExiledUntil(by) => Memo::ExiledUntil(by.relayout()),
            Memo::PhasedOutUntil(by) => Memo::PhasedOutUntil(by.relayout()),
            Memo::PhasedOutUntilRoll(player, most) => Memo::PhasedOutUntilRoll(player, most),
            Memo::PhasedOutWith(by) => Memo::PhasedOutWith(by.relayout()),
            Memo::Chosen(value) => Memo::Chosen(value.relayout()),
            Memo::ShelvedUnder(card) => Memo::ShelvedUnder(crate::relayout::card(card)),
            Memo::Really(card) => Memo::Really(crate::relayout::card(card)),
            Memo::PutOntoBattlefieldWith(link) => Memo::PutOntoBattlefieldWith(link.relayout()),
            Memo::AssimilatedWith(link) => Memo::AssimilatedWith(link.relayout()),
            Memo::CounterPutBy(link) => Memo::CounterPutBy(link.relayout()),
            Memo::PhasedOutUnder(player) => Memo::PhasedOutUnder(player),
            Memo::ControlledBy(player) => Memo::ControlledBy(player),
            Memo::PutOntoBattlefieldBy(player) => Memo::PutOntoBattlefieldBy(player),
            Memo::OwesSacrifice(card, n) => {
                Memo::OwesSacrifice(crate::relayout::card(card), number(n))
            }
            Memo::PartOf(of) => Memo::PartOf(slot(of)),
            Memo::LeftPileOf(by) => Memo::LeftPileOf(by.relayout()),
            Memo::FaceDownUnder(knew) => Memo::FaceDownUnder(knew),
            Memo::ExileViewers(viewers) => Memo::ExileViewers(viewers),
            Memo::Morphed => Memo::Morphed,
            Memo::TurnsUpWhenUsed => Memo::TurnsUpWhenUsed,
            Memo::Cast(matched) => Memo::Cast(matched),
            Memo::HadFlashback => Memo::HadFlashback,
            Memo::ClassLevel(level) => Memo::ClassLevel(level),
            Memo::Solved => Memo::Solved,
            Memo::Sector(sector) => Memo::Sector(sector),
            Memo::Attraction(place) => Memo::Attraction(place),
            Memo::WorldRank(rank) => Memo::WorldRank(rank),
            Memo::Monstrous => Memo::Monstrous,
            Memo::AttackedBattle => Memo::AttackedBattle,
            Memo::DealtCombatDamage => Memo::DealtCombatDamage,
            Memo::Marks(marks) => Memo::Marks(marks),
            Memo::LeftRight(mark) => Memo::LeftRight(mark),
            Memo::CombatBand(band) => Memo::CombatBand(slot(band)),
            Memo::Prepared(copy) => Memo::Prepared(copy.map(slot)),
            Memo::CastFromGraveyard(card_type) => Memo::CastFromGraveyard(card_type),
            Memo::Damaged => Memo::Damaged,
            Memo::NoncombatDamaged => Memo::NoncombatDamaged,
            Memo::CombatDamagedCreature => Memo::CombatDamagedCreature,
            Memo::DamagedAnotherCreature => Memo::DamagedAnotherCreature,
            Memo::DamageTaken(amount) => Memo::DamageTaken(number(amount)),
            Memo::Resolutions(k, n) => Memo::Resolutions(k, number(n)),
            Memo::AbilityUsedThisTurn(ability) => Memo::AbilityUsedThisTurn(ability.relayout()),
            Memo::Convoked(link) => Memo::Convoked(link.relayout()),
            Memo::WasAttachedTo(link) => Memo::WasAttachedTo(link.relayout()),
            Memo::ChosenAsEntered(link) => Memo::ChosenAsEntered(link.relayout()),
            Memo::CrewedBy(link) => Memo::CrewedBy(link.relayout()),
            Memo::DamagedBy(link) => Memo::DamagedBy(link.relayout()),
            Memo::DiedDamagedBy(link) => Memo::DiedDamagedBy(link.relayout()),
            Memo::DamagedThisGameBy(link) => Memo::DamagedThisGameBy(link.relayout()),
            Memo::ReturnSource(link) => Memo::ReturnSource(link.relayout()),
            Memo::ExileOfferedTo(player) => Memo::ExileOfferedTo(player),
            Memo::ExileOfferedBy(link) => Memo::ExileOfferedBy(link.relayout()),
            Memo::ExilesAsResolves(link) => Memo::ExilesAsResolves(link.relayout()),
            Memo::ConvokerLeft(link) => Memo::ConvokerLeft(link.relayout()),
            Memo::SoleTarget(link) => Memo::SoleTarget(link.relayout()),
            Memo::ResolvingTarget(link) => Memo::ResolvingTarget(link.relayout()),
            Memo::EmblemOf(link) => Memo::EmblemOf(link.relayout()),
            Memo::WasBlocking(link) => Memo::WasBlocking(link.relayout()),
            Memo::BlockedEarlierBy(link) => Memo::BlockedEarlierBy(link.relayout()),
            Memo::InBlockThisTurnWith(link) => Memo::InBlockThisTurnWith(link.relayout()),
            Memo::WasBlockedBy(link) => Memo::WasBlockedBy(link.relayout()),
            Memo::PutIntoGraveyardThisTurn(from) => Memo::PutIntoGraveyardThisTurn(from),
            Memo::PutIntoGraveyardThisCombat => Memo::PutIntoGraveyardThisCombat,
            Memo::BlockedThisTurn => Memo::BlockedThisTurn,
            Memo::CameUnderControlThisTurn => Memo::CameUnderControlThisTurn,
            Memo::DeclaredThisCombat => Memo::DeclaredThisCombat,
            Memo::CombatDamaged(players) => Memo::CombatDamaged(players),
            Memo::DamagedPlayers(players) => Memo::DamagedPlayers(players),
            Memo::AttackedOrBlockedSinceUpkeep(players) => {
                Memo::AttackedOrBlockedSinceUpkeep(players)
            }
            Memo::InBlockSinceUpkeep(players) => Memo::InBlockSinceUpkeep(players),
            Memo::Attacks(players, times) => Memo::Attacks(players, number(times)),
            Memo::RecentAttacks(by, attacked) => Memo::RecentAttacks(by, attacked),
            Memo::TurnsAttacked(by, turns) => Memo::TurnsAttacked(by, turns),
            Memo::Met(players, number) => Memo::Met(players, number),
            Memo::EnteredSinceTurnOf(players) => Memo::EnteredSinceTurnOf(players),
            Memo::BuriedWith(link) => Memo::BuriedWith(link.relayout()),
            Memo::SacrificedWith(link) => Memo::SacrificedWith(link.relayout()),
            Memo::ExiledFaceDownWith(link) => Memo::ExiledFaceDownWith(link.relayout()),
            Memo::Mounted(link) => Memo::Mounted(link.relayout()),
            Memo::Crewed(link) => Memo::Crewed(link.relayout()),
            Memo::TappedToPayFor(link) => Memo::TappedToPayFor(link.relayout()),
            Memo::Modes(picks) => Memo::Modes(picks),
            Memo::ColorsSpent(colors) => Memo::ColorsSpent(colors),
            Memo::ManaSpent(total) => Memo::ManaSpent(number(total)),
            Memo::ColorSpent(color, count) => Memo::ColorSpent(color, number(count)),
            Memo::ManaSpentFrom(mark, count) => Memo::ManaSpentFrom(mark, number(count)),
            Memo::ConvokedBy(creatures) => Memo::ConvokedBy(number(creatures)),
            Memo::NumberForSpell(count) => Memo::NumberForSpell(number(count)),
            Memo::EmergeToughness(toughness) => Memo::EmergeToughness(number(toughness)),
            Memo::DelvedKeywords(packed) => Memo::DelvedKeywords(packed),
            Memo::DelvedHexproof(packed) => Memo::DelvedHexproof(packed),
            Memo::Drawn => Memo::Drawn,
            Memo::LastDrawn => Memo::LastDrawn,
            Memo::CostAttackedPlayer(player) => Memo::CostAttackedPlayer(player),
            Memo::CostAttackedPlaneswalker(link) => Memo::CostAttackedPlaneswalker(link.relayout()),
            Memo::PairedWith(link) => Memo::PairedWith(link.relayout()),
            Memo::LastExiled(link) => Memo::LastExiled(link.relayout()),
            Memo::CreatedBy(link) => Memo::CreatedBy(link.relayout()),
            Memo::RingBearer(player) => Memo::RingBearer(player),
            Memo::Protector(player) => Memo::Protector(player),
            Memo::PairedUnder(player) => Memo::PairedUnder(player),
            Memo::Manifested => Memo::Manifested,
            Memo::CraftMaterial => Memo::CraftMaterial,
            Memo::NotedCardName(card) => Memo::NotedCardName(crate::relayout::card(card)),
            Memo::ExiledByAbilityOf(card) => Memo::ExiledByAbilityOf(crate::relayout::card(card)),
            Memo::ExiledBeforeShuffle(card) => {
                Memo::ExiledBeforeShuffle(crate::relayout::card(card))
            }
            Memo::TurnedFaceDown => Memo::TurnedFaceDown,
            Memo::CastFrom(zone) => Memo::CastFrom(zone),
            Memo::Spliced(card) => Memo::Spliced(crate::relayout::card(card)),
            Memo::Kicked(times) => Memo::Kicked(number(times)),
            Memo::Devoured(count) => Memo::Devoured(number(count)),
            Memo::DevouredMatching(count) => Memo::DevouredMatching(number(count)),
            Memo::Mutated(times) => Memo::Mutated(number(times)),
            Memo::GiftTo(player) => Memo::GiftTo(player),
            Memo::AbilityUsedOnce(ability) => Memo::AbilityUsedOnce(ability.relayout()),
            Memo::ModeChosen { ability, mode } => Memo::ModeChosen { ability, mode },
            Memo::ModeChosenThisTurn { ability, mode } => {
                Memo::ModeChosenThisTurn { ability, mode }
            }
            Memo::ReducedWith(link) => Memo::ReducedWith(link.relayout()),
            Memo::Holds(timestamp) => Memo::Holds(timestamp),
            Memo::TributePaid => Memo::TributePaid,
            Memo::Doors(face) => Memo::Doors(face),
            Memo::DiscardedOn { turn, by } => Memo::DiscardedOn { turn, by },
            Memo::LorePutBy(player) => Memo::LorePutBy(player),
            Memo::TargetedBy(player) => Memo::TargetedBy(player),
            Memo::LoyaltyExtra(player) => Memo::LoyaltyExtra(player),
            Memo::AlsoExertedBy(player) => Memo::AlsoExertedBy(player),
            Memo::CastRank(first, second) => Memo::CastRank(number(first), number(second)),
            Memo::CastOrdinal(in_turn, by_caster) => {
                Memo::CastOrdinal(number(in_turn), number(by_caster))
            }
            Memo::CastThisTurn(caster, kinds) => Memo::CastThisTurn(caster, number(kinds)),
            Memo::FirstEntry(under, kinds) => Memo::FirstEntry(under, number(kinds)),
            Memo::FirstEntryLastTurn(under, kinds) => {
                Memo::FirstEntryLastTurn(under, number(kinds))
            }
            Memo::HeldAsCast(held) => Memo::HeldAsCast(held),
            Memo::AmountAsCast(asked, amount) => Memo::AmountAsCast(asked, number(amount)),
            Memo::PhasesInTapped => Memo::PhasesInTapped,
            Memo::SpellTakenFrom(player) => Memo::SpellTakenFrom(player),
            Memo::ExiledBy(player) => Memo::ExiledBy(player),
            Memo::MadeExiledBy(player) => Memo::MadeExiledBy(player),
            Memo::ExilesInsteadFor(player) => Memo::ExilesInsteadFor(player),
            Memo::AssistUndone(mana) => Memo::AssistUndone(mana),
            Memo::AssistedBy(player, mana) => Memo::AssistedBy(player, mana),
            Memo::ExiledThisTurnBy(player) => Memo::ExiledThisTurnBy(player),
            Memo::SurveilledBy(player) => Memo::SurveilledBy(player),
            Memo::MilledThisTurn => Memo::MilledThisTurn,
            Memo::CrewedByKinds(kinds) => Memo::CrewedByKinds(number(kinds)),
            Memo::PhyrexianLife(symbols) => Memo::PhyrexianLife(symbols),
            Memo::PaidCounters(counter, count) => {
                Memo::PaidCounters(counter.relayout(), number(count))
            }
            Memo::CountersLeaving(counter, count) => {
                Memo::CountersLeaving(counter.relayout(), number(count))
            }
            Memo::NotedCounters(counter, count) => {
                Memo::NotedCounters(counter.relayout(), number(count))
            }
            Memo::TimesPaid(index, count) => Memo::TimesPaid(index, number(count)),
            Memo::GrantedReplicate(count, giver) => {
                Memo::GrantedReplicate(number(count), giver.map(slot))
            }
            Memo::AddedParts(count) => Memo::AddedParts(count),
            Memo::GrantedReplicateLife(symbols) => Memo::GrantedReplicateLife(symbols),
            Memo::GrantedReplicateCost(rule, count) => {
                Memo::GrantedReplicateCost(rule, number(count))
            }
            Memo::EnteredFrom(zone) => Memo::EnteredFrom(zone),
            Memo::SecretChoice { number, by } => Memo::SecretChoice { number, by },
            Memo::SecretOpponent { chosen, by } => Memo::SecretOpponent { chosen, by },
            Memo::FaceUnderCopy(face) => Memo::FaceUnderCopy(face),
            Memo::NotedLife(life) => Memo::NotedLife(super::PackedLife(number(life.0))),
            Memo::EntryLifePaid(life) => Memo::EntryLifePaid(super::PackedLife(number(life.0))),
            Memo::NotedType(number) => Memo::NotedType(number),
            Memo::StoredDie(sides, value) => Memo::StoredDie(sides, number(value)),
            Memo::NotedMana(types) => Memo::NotedMana(types),
            Memo::NotedManaOf(color, count) => Memo::NotedManaOf(color, number(count)),
            Memo::LinkedPlayer(player) => Memo::LinkedPlayer(player),
            Memo::AbilityTriggered { card, ability } => Memo::AbilityTriggered {
                card: crate::relayout::card(card),
                ability,
            },
        }
    }

    /// The zone of an object that remembers it: a permanent remembers its spell, a card in
    /// exile what exiled it.
    #[inline]
    pub(super) fn zone(self) -> Zone {
        match self {
            Memo::Paid(_)
            | Memo::X(_)
            | Memo::Chosen(_)
            | Memo::ShelvedUnder(_)
            | Memo::SecretChoice { .. }
            | Memo::SecretOpponent { .. }
            | Memo::FaceUnderCopy(_)
            | Memo::NotedLife(_)
            | Memo::NotedCardName(_)
            | Memo::EntryLifePaid(_)
            | Memo::NotedType(_)
            | Memo::StoredDie(..)
            | Memo::NotedMana(_)
            | Memo::NotedManaOf(..)
            | Memo::LinkedPlayer(_)
            | Memo::Really(_)
            | Memo::PutOntoBattlefieldWith(_)
            | Memo::AssimilatedWith(_)
            | Memo::CounterPutBy(_)
            | Memo::CreatedBy(_)
            | Memo::PhasedOutUnder(_)
            | Memo::PhasedOutUntil(_)
            | Memo::PhasedOutUntilRoll(..)
            | Memo::PhasesInTapped
            | Memo::ControlledBy(_)
            | Memo::OwesSacrifice(..)
            | Memo::PutOntoBattlefieldBy(_)
            | Memo::FaceDownUnder(_)
            | Memo::Morphed
            | Memo::TurnsUpWhenUsed
            | Memo::DamageTaken(_)
            | Memo::Damaged
            | Memo::NoncombatDamaged
            | Memo::CombatDamagedCreature
            | Memo::DamagedAnotherCreature
            | Memo::Resolutions(..)
            | Memo::AbilityUsedThisTurn(_)
            | Memo::AbilityTriggered { .. }
            | Memo::CastFromGraveyard(_)
            | Memo::Cast(_)
            | Memo::HadFlashback
            | Memo::ClassLevel(_)
            | Memo::CombatBand(_)
            | Memo::LeftRight(_)
            | Memo::Solved
            | Memo::Sector(_)
            | Memo::WorldRank(_)
            | Memo::Monstrous
            | Memo::AttackedBattle
            | Memo::DealtCombatDamage
            | Memo::Marks(_)
            | Memo::Prepared(_)
            | Memo::Convoked(_)
            | Memo::ChosenAsEntered(_)
            | Memo::WasAttachedTo(_)
            | Memo::CrewedBy(_)
            | Memo::CrewedByKinds(_)
            | Memo::Mounted(_)
            | Memo::Crewed(_)
            | Memo::TappedToPayFor(_)
            | Memo::DamagedBy(_)
            | Memo::DamagedThisGameBy(_)
            | Memo::PhasedOutWith(_)
            | Memo::WasBlocking(_)
            | Memo::BlockedEarlierBy(_)
            | Memo::InBlockThisTurnWith(_)
            | Memo::WasBlockedBy(_)
            | Memo::ManaSpent(_)
            | Memo::ColorSpent(_, _)
            | Memo::ManaSpentFrom(_, _)
            | Memo::NumberForSpell(_)
            | Memo::ConvokedBy(_)
            | Memo::EmergeToughness(_)
            | Memo::DelvedKeywords(_)
            | Memo::DelvedHexproof(_)
            | Memo::PairedWith(_)
            | Memo::LastExiled(_)
            | Memo::PairedUnder(_)
            | Memo::RingBearer(_)
            | Memo::Protector(_)
            | Memo::Manifested
            | Memo::TurnedFaceDown
            | Memo::CastFrom(_)
            | Memo::HeldAsCast(_)
            | Memo::EnteredFrom(_)
            | Memo::Kicked(_)
            | Memo::Devoured(_)
            | Memo::DevouredMatching(_)
            | Memo::Mutated(_)
            | Memo::GiftTo(_)
            | Memo::AbilityUsedOnce(_)
            | Memo::ModeChosen { .. }
            | Memo::ModeChosenThisTurn { .. }
            | Memo::ReducedWith(_)
            | Memo::Holds(_)
            | Memo::LorePutBy(_)
            | Memo::TargetedBy(_)
            | Memo::LoyaltyExtra(_)
            | Memo::AlsoExertedBy(_)
            | Memo::Doors(_)
            | Memo::TributePaid
            | Memo::CastThisTurn(..)
            | Memo::CombatDamaged(_)
            | Memo::DamagedPlayers(_)
            | Memo::AttackedOrBlockedSinceUpkeep(_)
            | Memo::InBlockSinceUpkeep(_)
            | Memo::Attacks(..)
            | Memo::RecentAttacks(..)
            | Memo::TurnsAttacked(..)
            | Memo::BlockedThisTurn
            | Memo::CameUnderControlThisTurn
            | Memo::DeclaredThisCombat
            | Memo::Met(..)
            | Memo::EnteredSinceTurnOf(_)
            | Memo::FirstEntry(..)
            | Memo::FirstEntryLastTurn(..)
            | Memo::CountersLeaving(..)
            | Memo::PaidCounters(..)
            | Memo::ExilesInsteadFor(_) => Zone::Battlefield,
            Memo::ExiledWith(_)
            | Memo::ExiledBy(_)
            | Memo::MadeExiledBy(_)
            | Memo::ExiledThisTurnBy(_)
            | Memo::LastChosenBy(_)
            | Memo::ExiledFor(_)
            | Memo::EncodedOn(_)
            | Memo::ExiledCombatCast(_)
            | Memo::Haunts(_)
            | Memo::ExiledUntil(_)
            | Memo::LeftPileOf(_)
            | Memo::ExileViewers(_)
            | Memo::ExiledFaceDownWith(_)
            | Memo::CraftMaterial
            | Memo::ExiledByAbilityOf(_)
            | Memo::NotedCounters(..)
            | Memo::ExiledBeforeShuffle(_) => Zone::Exile,
            Memo::PartOf(_) => Zone::Merged,
            Memo::EmblemOf(_) | Memo::Attraction(_) => Zone::Command,
            Memo::DiscardedOn { .. }
            | Memo::SacrificedWith(_)
            | Memo::BuriedWith(_)
            | Memo::DiedDamagedBy(_)
            | Memo::PutIntoGraveyardThisCombat
            | Memo::PutIntoGraveyardThisTurn(_)
            | Memo::SurveilledBy(_)
            | Memo::MilledThisTurn => Zone::Graveyard,
            Memo::Modes(_)
            | Memo::AssistedBy(..)
            | Memo::ColorsSpent(_)
            | Memo::Spliced(_)
            | Memo::CastRank(..)
            | Memo::CastOrdinal(..)
            | Memo::AmountAsCast(..)
            | Memo::SpellTakenFrom(_)
            | Memo::ExileOfferedTo(_)
            | Memo::SoleTarget(_)
            | Memo::ResolvingTarget(_)
            | Memo::ReturnSource(_)
            | Memo::ExileOfferedBy(_)
            | Memo::ExilesAsResolves(_)
            | Memo::ConvokerLeft(_)
            | Memo::PhyrexianLife(_)
            | Memo::GrantedReplicate(..)
            | Memo::GrantedReplicateCost(..)
            | Memo::AddedParts(_)
            | Memo::GrantedReplicateLife(_)
            | Memo::TimesPaid(..) => Zone::Stack,
            Memo::Drawn
            | Memo::LastDrawn
            | Memo::AssistUndone(_)
            | Memo::CostAttackedPlayer(_)
            | Memo::CostAttackedPlaneswalker(_) => Zone::Hand,
        }
    }
}
