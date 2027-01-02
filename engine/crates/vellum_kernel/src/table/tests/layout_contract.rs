//! The shared kernel layout: the numbers that tickets working in parallel each take one of,
//! the bits each store keeps them in, and the sizes that must not grow. A new casting kind,
//! memo, mark or flag takes the next free number and adds its line here. An event kind states
//! its number in its enum, so a new one needs no line here: the lines below catch a change to the
//! number of one that exists. No capability has a line here. Its number is only its bit in a
//! [`Capabilities`], and a rebase may give a new one another number, which a line would contradict.

use crate::counters::StoredKind;
use crate::format::fixtures::{COMMANDER_FORMAT, SHARED_ZONES_FORMAT};
use std::hash::{Hash, Hasher};

use vellum_card::{
    AbilityIx, CastingKind, CastingKinds, Castings, Keywords, ManaColor, ObjectAbility,
    PermitStatus, PlayerDesignation, PlayerRules,
};

use crate::effects::{ContinuousEffect, Permission};
use crate::event::{Event, EventKind};
use crate::fit::Misfit;
use crate::format::{DeckRoles, Format, FormatRules, SeatRange, StartingLife};
use crate::ids::{LargeSlot, Seat, Slot, SlotId};
use crate::layout::{Large, Layout, Small};
use crate::memos::{AbilityKey, Link, Memo, ObjectMarks, Remembered};
use crate::player_marks::{DayNight, PlayerMarks};
use crate::player_set::PlayerSet;
use crate::profile::Profile;
use crate::stack::TriggerInfo;
use crate::state::State;
use crate::store::Duration;
use crate::table::{Capabilities, Capability, GameTable, TableError};
use crate::trackers::{Count, SMALL_PLACES, TALLY_PLACES, TurnFlag};

/// The discriminant a derived `Hash` writes first: an enum's variant number.
fn variant(value: &impl Hash) -> isize {
    let bytes: [u8; size_of::<isize>()] = hashed(value)[..size_of::<isize>()]
        .try_into()
        .expect("a discriminant");
    isize::from_ne_bytes(bytes)
}

#[test]
fn layout_contract() {
    numbers();
    event_numbers();
    keyword_bits();
    store_bits();
    turn_trackers();
    casting_values();
    durations();
    assert_eq!(size_of::<PlayerMarks>(), 8);
    assert_eq!(size_of::<CastingKinds>(), 2);
    assert!(size_of::<Remembered<Small>>() <= 4);
    assert_eq!(size_of::<Event<Small>>(), 56);
    assert_eq!(size_of::<TriggerInfo<Small>>(), 6);
    // Firebending's flag lives in a restriction bit of the existing entry. Half of an entry is
    // the permanent that made the mana, a slot and an incarnation, for an ability that asks which
    // spells were cast with it.
    assert_eq!(size_of::<crate::mana_memory::RememberedMana<Small>>(), 10);
    // An activated ability's paid object fits in the stack item's padding.
    assert_eq!(size_of::<crate::state::StackEntry<Small>>(), 52);
    seats();
}

/// How many players each layout seats, and where each seat's deck sits among its slots.
fn seats() {
    assert_eq!(Seat::MAX, 6);
    assert_eq!(
        (Slot::PLAYERS, Slot::DECK_SLOTS, Slot::COUNT),
        (2, 100, 255)
    );
    assert_eq!(
        (LargeSlot::PLAYERS, LargeSlot::DECK_SLOTS, LargeSlot::COUNT),
        (6, 256, 2048)
    );
    assert_eq!(LargeSlot::POOL, 1536);
    assert_eq!(size_of::<<Small as Layout>::Seating>(), 0);
    assert_eq!(size_of::<<Large as Layout>::PerPlayer<u8>>(), Seat::MAX);
    assert_eq!(size_of::<PlayerMarks<Large>>(), 40);
}

/// The event kinds, casting kinds and memo variants, by number. The event
/// variants are [`event_numbers`].
fn numbers() {
    assert_eq!(Capabilities::BITS, 448);

    let kinds = [
        (EventKind::Blocked, 22),
        (EventKind::CountersRemoved, 23),
        (EventKind::DealtDamage, 24),
        (EventKind::Tapped, 25),
        (EventKind::Untapped, 26),
        (EventKind::LifeGained, 27),
        (EventKind::LifeLost, 28),
        (EventKind::Sacrificed, 29),
        (EventKind::Cycled, 30),
        (EventKind::CountersPut, 31),
        (EventKind::Crime, 32),
        (EventKind::SpellCopied, 33),
        (EventKind::Transformed, 34),
        (EventKind::RingTempted, 35),
        (EventKind::Acted, 36),
        (EventKind::TappedForMana, 37),
        (EventKind::DiscardBatch, 38),
        (EventKind::Played, 39),
        (EventKind::DealtTotal, 40),
        (EventKind::PlayerLost, 41),
        (EventKind::ControlChanged, 42),
        (EventKind::DoorUnlocked, 44),
        (EventKind::BecomesAttached, 45),
        (EventKind::TappedTogether, 46),
        (EventKind::ExcessDamage, 47),
        (EventKind::UntappedInStep, 48),
        (EventKind::PlayerCounters, 49),
        (EventKind::BecomesPlotted, 50),
        (EventKind::ExiledToCraft, 51),
        (EventKind::FinalSagaChapter, 52),
        (EventKind::PhasesIn, 53),
        (EventKind::LifeLostExactly, 54),
        (EventKind::ManaAbilityResolved, 55),
        (EventKind::DiscardedByOpponent, 58),
        (EventKind::BecomesRenowned, 59),
        (EventKind::BecomesUnattached, 60),
        (EventKind::Fights, 61),
        (EventKind::DestroyedByOpponent, 62),
        (EventKind::PutIntoLibrary, 63),
    ];
    for (kind, bit) in kinds {
        assert_eq!(kind as u8, bit, "{kind:?}");
    }

    // Casting kinds: their places in the list, the first byte's alternative codes and the
    // second byte's bits and codes.
    let casting = [
        (CastingKind::Madness, 14),
        (CastingKind::Blitz, 15),
        (CastingKind::Foretell, 16),
        (CastingKind::Bargain, 17),
        (CastingKind::Gift, 18),
        (CastingKind::Spectacle, 19),
        (CastingKind::Surge, 20),
        (CastingKind::WebSlinging, 21),
        (CastingKind::Sneak, 22),
        (CastingKind::Evidence, 23),
        (CastingKind::Additional, 24),
        (CastingKind::Freerunning, 26),
        (CastingKind::Awaken, 27),
        (CastingKind::FromGraveyard, 28),
        (CastingKind::Prowl, 29),
        (CastingKind::Teamwork, 30),
        (CastingKind::MoreThanMeetsTheEye, 31),
        (CastingKind::Emerge, 32),
    ];
    for (kind, index) in casting {
        assert_eq!(kind.index(), index, "{kind:?}");
        assert_eq!(CastingKinds::NONE.with(kind).bits(), 1 << index, "{kind:?}");
        if index >= 17 {
            // Kept in the second byte, which a cast trigger's controller does not store.
            assert_eq!(CastingKinds::NONE.with(kind).packed(), 0, "{kind:?}");
        }
    }
    let code = |kind| CastingKinds::NONE.with(kind).packed() >> 3;
    assert_eq!(code(CastingKind::Flashback), 10);
    assert_eq!(code(CastingKind::Madness), 11);
    assert_eq!(code(CastingKind::Blitz), 12);
    assert_eq!(code(CastingKind::Foretell), 13);
    assert_eq!(code(CastingKind::Mayhem), 14);
    assert_eq!(CastingKind::Mayhem.index(), 25);
    assert_eq!(CastingKinds::NONE.with(CastingKind::Bargain).packed(), 0);
    assert_eq!(CastingKinds::NONE.with(CastingKind::Gift).packed(), 0);

    // Memo variants from number 29 on, in the order their hashes number them. A new variant goes
    // at the end, of the enum and of this list, so that two changes that each add one write no
    // number and both additions merge.
    let link: Link<Small> = Link::to(crate::object::ObjectRef::default());
    let memos = [
        Memo::AbilityUsedThisTurn(own(0)),
        Memo::Marks(ObjectMarks::SKIPS_NEXT_UNTAP),
        Memo::PairedWith(link),
        Memo::RingBearer(Seat::P0),
        Memo::Protector(Seat::P0),
        Memo::Manifested,
        Memo::CastFrom(vellum_card::Zone::Hand),
        Memo::HadFlashback,
        Memo::Spliced(crate::ids::CardIx::default()),
        Memo::Kicked(1),
        Memo::Devoured(1),
        Memo::GiftTo(Seat::P1),
        Memo::AbilityUsedOnce(own(0)),
        Memo::ReducedWith(link),
        Memo::PairedUnder(Seat::P0),
        Memo::Holds([0, 0]),
        Memo::TributePaid,
        Memo::Resolutions(0, 1),
        Memo::Damaged,
        Memo::DiscardedOn {
            turn: 1,
            by: Seat::P0,
        },
        Memo::ModeChosen {
            ability: 0,
            mode: vellum_card::ModeIx::new(0),
        },
        Memo::LastChosenBy(link),
        Memo::WasAttachedTo(link),
        Memo::CrewedBy(link),
        Memo::LorePutBy(Seat::P0),
        Memo::CastRank(1, 1),
        Memo::CastThisTurn(Seat::P0, 1),
        Memo::FirstEntry(Seat::P0, 1),
        Memo::ModeChosenThisTurn {
            ability: 0,
            mode: vellum_card::ModeIx::new(0),
        },
        Memo::Doors(vellum_card::FaceIx::LOCKED),
        Memo::HeldAsCast(1),
        Memo::BuriedWith(link),
        Memo::Mounted(link),
        Memo::TargetedBy(Seat::P0),
        Memo::PutIntoGraveyardThisTurn(vellum_card::Zone::Library),
        Memo::DamagedBy(link),
        Memo::CombatDamaged(PlayerSet::only(Seat::P0)),
        Memo::EnteredFrom(vellum_card::Zone::Graveyard),
        Memo::AbilityTriggered {
            card: crate::ids::CardIx::default(),
            ability: 0,
        },
        Memo::TurnedFaceDown,
        Memo::ManaSpentFrom(0, 1),
        Memo::SecretChoice {
            number: 1,
            by: Seat::P0,
        },
        Memo::SpellTakenFrom(Seat::P0),
        Memo::CrewedByKinds(1),
        Memo::SoleTarget(link),
        Memo::CraftMaterial,
        Memo::DamageTaken(1),
        Memo::PhyrexianLife(1),
        Memo::WasBlocking(link),
        Memo::WasBlockedBy(link),
        Memo::Met(PlayerSet::only(Seat::P0), 0),
        Memo::NotedType(1),
        Memo::AttackedBattle,
        Memo::NoncombatDamaged,
        Memo::AmountAsCast(1, 1),
        Memo::ExiledBy(Seat::P0),
        Memo::ChosenAsEntered(link),
        Memo::ConvokedBy(1),
        Memo::NotedLife(crate::memos::PackedLife(-1)),
        Memo::FaceUnderCopy(vellum_card::FaceIx::BACK),
        Memo::PhasedOutUntil(link),
        Memo::ExiledFor(link),
        Memo::Attacks(PlayerSet::only(Seat::P0), 1),
        Memo::Mutated(1),
        Memo::PutIntoGraveyardThisCombat,
        Memo::BlockedThisTurn,
        Memo::EmblemOf(link),
        Memo::DeclaredThisCombat,
        Memo::ExileViewers(PlayerSet::only(Seat::P0)),
        Memo::BlockedEarlierBy(link),
        Memo::ExiledFaceDownWith(link),
        Memo::ReturnSource(link),
        Memo::CombatDamagedCreature,
        Memo::DelvedKeywords([1, 0]),
        Memo::DelvedHexproof([1, 0]),
        Memo::FirstEntryLastTurn(Seat::P0, 1),
        Memo::EncodedOn(link),
        Memo::CreatedBy(link),
        Memo::CastOrdinal(1, 1),
        Memo::LoyaltyExtra(Seat::P0),
        Memo::DevouredMatching(1),
        Memo::EnteredSinceTurnOf(PlayerSet::only(Seat::P0)),
        Memo::Haunts(link),
        Memo::CameUnderControlThisTurn,
        Memo::LinkedPlayer(Seat::P0),
        Memo::AttackedOrBlockedSinceUpkeep(PlayerSet::only(Seat::P0)),
        Memo::PaidCounters(
            StoredKind::new(vellum_card::CounterKind::PlusOne).unwrap(),
            1,
        ),
        Memo::GrantedReplicate(1, None),
        Memo::InBlockThisTurnWith(link),
        Memo::GrantedReplicateLife(1),
        Memo::GrantedReplicateCost(crate::rule_changes::RuleId::default(), 1),
        Memo::AssimilatedWith(link),
        Memo::ExiledThisTurnBy(Seat::P0),
        Memo::NotedMana(1),
        Memo::Sector(vellum_card::Sector::Alpha),
        Memo::DealtCombatDamage,
        Memo::Crewed(link),
        Memo::RecentAttacks(Seat::P0, crate::memos::RecentAttacks::on(Seat::P1)),
        Memo::WorldRank([1, 0]),
        Memo::DamagedAnotherCreature,
        Memo::SurveilledBy(Seat::P0),
        Memo::ExiledCombatCast(link),
        Memo::SecretOpponent {
            chosen: Seat::P1,
            by: Seat::P0,
        },
        Memo::NumberForSpell(1),
        Memo::ExileOfferedBy(link),
        Memo::ExileOfferedTo(Seat::P0),
        Memo::ExilesAsResolves(link),
        Memo::MilledThisTurn,
        Memo::PhasesInTapped,
        Memo::LeftRight(crate::memos::PileMark::attacker(
            1,
            vellum_card::PileSide::Left,
        )),
        Memo::NotedManaOf(vellum_card::ManaColor::White, 1),
        Memo::LastExiled(link),
        Memo::EmergeToughness(1),
        Memo::ConvokerLeft(link),
        Memo::EntryLifePaid(crate::memos::PackedLife(1)),
        Memo::DamagedPlayers(PlayerSet::only(Seat::P0)),
        Memo::DamagedThisGameBy(link),
        Memo::TurnsAttacked(Seat::P0, crate::memos::TurnsAttacked::default()),
        Memo::MadeExiledBy(Seat::P0),
        Memo::ExiledByAbilityOf(crate::ids::CardIx::default()),
        Memo::AssistUndone(1),
        Memo::AddedParts(1),
        Memo::TimesPaid(0, 1),
        Memo::PutOntoBattlefieldBy(Seat::P0),
        Memo::CounterPutBy(link),
        Memo::AssistedBy(Seat::P0, 1),
        Memo::NotedCardName(crate::ids::CardIx::default()),
        Memo::ExilesInsteadFor(Seat::P0),
        Memo::InBlockSinceUpkeep(PlayerSet::only(Seat::P0)),
        Memo::TappedToPayFor(link),
        Memo::DiedDamagedBy(link),
        Memo::Attraction(crate::attractions::AttractionPlace::Opened),
        Memo::ExiledBeforeShuffle(crate::ids::CardIx::default()),
        Memo::StoredDie(6, 3),
        Memo::NotedCounters(
            StoredKind::new(vellum_card::CounterKind::PlusOne).unwrap(),
            1,
        ),
        Memo::LastDrawn,
        Memo::OwesSacrifice(crate::ids::CardIx::default(), 1),
        Memo::SacrificedWith(link),
        Memo::ResolvingTarget(link),
        Memo::PhasedOutUntilRoll(Seat::P0, 3),
        Memo::PhasedOutWith(link),
        Memo::ShelvedUnder(crate::ids::CardIx::default()),
        Memo::AlsoExertedBy(Seat::P1),
        Memo::CountersLeaving(
            StoredKind::new(vellum_card::CounterKind::PlusOne).unwrap(),
            1,
        ),
    ];
    for (number, memo) in (29..).zip(memos) {
        assert_eq!(variant(&memo), number, "{memo:?}");
    }
    // An own ability's use hashes as its index byte alone, as it did before other kinds of
    // ability had keys, and every other kind adds a kind byte before it.
    let after_variant = |memo: Memo<Small>| hashed(&memo)[size_of::<isize>()..].to_vec();
    assert_eq!(after_variant(Memo::AbilityUsedOnce(own(3))), [3]);
    assert_eq!(
        after_variant(Memo::AbilityUsedOnce(AbilityKey::of(
            ObjectAbility::Granted(3)
        ))),
        [1, 3]
    );
    assert_eq!(
        after_variant(Memo::AbilityUsedThisTurn(AbilityKey::of(
            ObjectAbility::Merged(1, AbilityIx::new(3))
        ))),
        [0x41, 3]
    );
    assert_eq!(
        after_variant(Memo::AbilityUsedThisTurn(AbilityKey::lent_by(
            Slot::new(9),
            ObjectAbility::own(3)
        ))),
        [0x83, 9]
    );
}

/// The use memo key of the own ability at `index`.
fn own(index: u8) -> AbilityKey {
    AbilityKey::of(ObjectAbility::own(index))
}

/// The event variants, in the order their hashes number them.
fn event_numbers() {
    let object = crate::object::ObjectRef::default();
    let events: [(Event<Small>, isize); 5] = [
        (
            Event::Cycled {
                player: Seat::P0,
                card: object,
                x: 0,
            },
            47,
        ),
        (Event::Crime { player: Seat::P0 }, 48),
        (
            Event::SpellCopied {
                copy: object,
                controller: Seat::P0,
            },
            49,
        ),
        (
            Event::LeftGame {
                player: Seat::P0,
                cause: crate::event::LossCause::Concede,
            },
            50,
        ),
        (Event::Unblocked { attacker: object }, 54),
    ];
    for (event, number) in events {
        assert_eq!(variant(&event), number, "{event:?}");
    }
}

/// The bits of the keywords.
fn keyword_bits() {
    let keywords = [
        (Keywords::DEFENDER, 38),
        (Keywords::FEAR, 39),
        (Keywords::INTIMIDATE, 40),
        (Keywords::SKULK, 41),
        (Keywords::HORSEMANSHIP, 42),
        (Keywords::FLANKING, 43),
        (Keywords::INFECT, 44),
        (Keywords::WITHER, 45),
        (Keywords::DECAYED, 46),
        (Keywords::CANT_BLOCK, 47),
        (Keywords::HEXPROOF_FROM_MONOCOLORED, 48),
        (Keywords::HEXPROOF_FROM_INSTANTS, 49),
        (Keywords::HEXPROOF_FROM_ABILITIES, 50),
        (Keywords::HEXPROOF_FROM_MULTICOLORED, 51),
        (Keywords::READ_AHEAD, 52),
        (Keywords::UNTARGETABLE_BY_NONGREEN, 53),
        (Keywords::TRAMPLE_OVER_PLANESWALKERS, 54),
        (Keywords::HEXPROOF_FROM_PLANESWALKERS, 55),
        (Keywords::STORIED, 56),
        (Keywords::SPACE_SCULPTOR, 57),
        (Keywords::PHASING, 58),
        (Keywords::HEXPROOF_FROM_ARTIFACTS, 59),
        (Keywords::HEXPROOF_FROM_CREATURES, 60),
        (Keywords::HEXPROOF_FROM_ENCHANTMENTS, 61),
    ];
    for (keyword, bit) in keywords {
        assert_eq!(keyword.0, 1 << bit, "{keyword:?}");
    }
}

/// The bits of the object marks, the player rules and the player marks.
fn store_bits() {
    let marks = [
        (ObjectMarks::SKIPS_NEXT_UNTAP, 0),
        (ObjectMarks::RENOWNED, 1),
        (ObjectMarks::SADDLED, 2),
        (ObjectMarks::ECHO_DUE, 3),
        (ObjectMarks::EXERTED, 4),
        (ObjectMarks::SUSPECTED, 8),
        (ObjectMarks::HARNESSED, 9),
        (ObjectMarks::COUNTERS_PUT, 10),
        (ObjectMarks::SUSPEND, 11),
        (ObjectMarks::DEALT_DAMAGE, 12),
        (ObjectMarks::ATTACKED_THIS_COMBAT, 13),
        (ObjectMarks::PLUS_ONE_PUT, 14),
        (ObjectMarks::ACTIVATED_THIS_TURN, 15),
        (ObjectMarks::LOYALTY_AGAIN, 11),
        (ObjectMarks::RETURNING, 14),
        (ObjectMarks::EXILED_LEAVING_STACK, 0),
    ];
    for (mark, bit) in marks {
        assert_eq!(mark.bits(), 1 << bit, "{mark:?}");
    }
    // Exert keeps the exerting player's seat in the three bits above `EXERTED`.
    for seat in Seat::ALL {
        let exerted = ObjectMarks::exerted_by(seat);
        assert!(ObjectMarks::EXERT.contains(exerted), "{seat:?}");
        assert_eq!(exerted.exerter(), Some(seat));
    }

    let player_rules = [
        (PlayerRules::CANT_GAIN_LIFE, 10),
        (PlayerRules::LOOK_AT_TOP_OF_LIBRARY, 11),
        (PlayerRules::TOP_CARD_REVEALED, 12),
        (PlayerRules::CANT_LOSE_GAME, 13),
        (PlayerRules::CANT_WIN_GAME, 14),
        (PlayerRules::SHROUD, 15),
        (PlayerRules::keeps_unspent_mana(ManaColor::White), 16),
        (PlayerRules::keeps_unspent_mana(ManaColor::Colorless), 21),
        (PlayerRules::unspent_mana_becomes(ManaColor::White), 22),
        (PlayerRules::unspent_mana_becomes(ManaColor::Colorless), 27),
        (PlayerRules::PROTECTION_FROM_OPPONENTS, 28),
        (PlayerRules::ACTIVATE_EXHAUST_AGAIN, 29),
        (PlayerRules::LOOK_AT_OPPONENTS_FACE_DOWN, 30),
        (PlayerRules::HAND_REVEALED, 34),
        (PlayerRules::DRAWS_REVEALED, 37),
        (PlayerRules::CANT_LOSE_LIFE, 38),
        (PlayerRules::NO_LIFE_LOSS_FROM_DAMAGE, 39),
        (PlayerRules::UNSPENT_MANA_LOSES_LIFE, 40),
    ];
    for (rule, bit) in player_rules {
        assert_eq!(rule.bits(), 1 << bit, "{rule:?}");
    }

    // PlayerMarks: `holders` then `game`.
    let bytes = |write: fn(&mut PlayerMarks)| {
        let mut marks = PlayerMarks::default();
        write(&mut marks);
        marks.bytes()
    };
    let monarch = |m: &mut PlayerMarks| m.set_holder(PlayerDesignation::Monarch, Some(Seat::P1));
    assert_eq!(bytes(monarch), [0b10, 0]);
    let initiative =
        |m: &mut PlayerMarks| m.set_holder(PlayerDesignation::Initiative, Some(Seat::P0));
    assert_eq!(bytes(initiative), [0b01 << 2, 0]);
    assert_eq!(
        bytes(|m| m.give(PlayerDesignation::CitysBlessing, Seat::P0)),
        [1 << 4, 0]
    );
    assert_eq!(
        bytes(|m| m.give(PlayerDesignation::CitysBlessing, Seat::P1)),
        [1 << 5, 0]
    );
    assert_eq!(
        bytes(|m| m.give(PlayerDesignation::EnduringStory, Seat::P0)),
        [1 << 6, 0]
    );
    assert_eq!(
        bytes(|m| m.give(PlayerDesignation::EnduringStory, Seat::P1)),
        [1 << 7, 0]
    );
    assert_eq!(bytes(|m| m.set_day_night(DayNight::Day)), [0, 1]);
    assert_eq!(bytes(|m| m.set_day_night(DayNight::Night)), [0, 2]);
    assert_eq!(bytes(|m| m.set_speed(Seat::P0, 4)), [0, 4 << 2]);
    assert_eq!(bytes(|m| m.set_speed(Seat::P1, 4)), [0, 4 << 5]);
}

/// The per-player turn counts, in the order the shared layout contract gives: the table
/// assigns their places, which are as many in `Large` as two of each, and five in `Small`.
const COUNTS: &[Count] = &[
    Count::SpellsCast,
    Count::CardsDrawn,
    Count::DrewInDrawStep,
    Count::AttackersDeclared,
    Count::LifeLost,
    Count::LifeGained,
    Count::CreaturesDied,
    Count::Descended,
    Count::Crimes,
    Count::ManaSpentOnSpells,
    Count::PermanentsSacrificed,
    Count::LandsEntered,
    Count::CardsDiscarded,
    Count::CreaturesEntered,
    Count::ArtifactsEntered,
    Count::SpellKindsCast,
    Count::Bends,
    Count::TokensCreated,
    Count::AttackerKinds,
    Count::CombatDamageTaken,
    Count::CombatDamagerKinds,
    Count::CardsLeftGraveyard,
    Count::CoinsFlipped,
    Count::ExhaustActivations,
    Count::EquipActivations,
    Count::CreaturesExiled,
    Count::EnteredKinds,
    Count::EnteredKindsAgain,
    Count::SacrificedKinds,
    Count::SpellKindsCastAgain,
    Count::AttackerKindsThisCombat,
    Count::SpellsCastFromHand,
    Count::FaceDownPlays,
    Count::NoncombatDamageWhite,
    Count::NoncombatDamageBlue,
    Count::NoncombatDamageBlack,
    Count::NoncombatDamageRed,
    Count::NoncombatDamageGreen,
    Count::InstantsAndSorceriesCast,
    Count::CreaturesLeft,
    Count::DamageSources,
    Count::CreaturesAttacked,
    Count::CardsPutIntoExile,
    Count::AttackedPlayers,
    Count::EnergyPaidOrLost,
    Count::CombatDamageDealtKinds,
    Count::AttackedPlayersThemselves,
    Count::AttackedPlayersThisCombat,
    Count::AttackedPlayersOwnTurn,
    Count::CountersPut,
    Count::PlusOneCountersPut,
    Count::CombatDamageSinceOwnTurn,
    Count::ExcessDamaged,
    Count::ArtifactActivations,
    Count::DamageTaken,
    Count::PlusOnePutOnCreatures,
    Count::AttackedPowerThisCombat,
    Count::Ventures,
    Count::NoncombatDamageTaken,
    Count::CardsCycled,
    Count::PlusOnePutOnOwnCreatures,
    Count::Investigations,
    Count::Surveils,
    Count::AttackersDeclaredThisCombat,
    Count::PlaneswalkerLoyaltyActivations,
    Count::LibrarySearches,
    Count::NoncreaturesDestroyedByOpponents,
    Count::CreatureSpellsCounteredByOpponents,
    Count::CreaturesDealingDamage,
    Count::DilemmasFaced,
    Count::SpellsCastManaValue,
    Count::OwnCreatureAimed,
    Count::SpellTypesCast,
    Count::TokensMade,
    Count::CounteredKinds,
    Count::WouldDraw,
    Count::AttackedPowerEarlierCombats,
    Count::PowerUpActivations,
    Count::GreatestDamage,
    Count::GuessesAndPiles,
    Count::SacrificedTypes,
    Count::LastSpellColors,
    Count::NontokensPut,
    Count::SpellsCastOwnTurn,
    Count::NontokensPutOwnTurn,
    Count::GraveyardActivations,
    Count::LandsTappedForMana,
    Count::WouldDrawInStep,
    Count::CardsForetold,
    Count::DiceRolled,
    Count::AttractionsVisited,
];

/// The bits of the turn flags, and the places of the turn counts.
fn turn_trackers() {
    let flags = [
        (TurnFlag::DealtDamage, 3, Capability::DealtDamageThisTurn),
        (TurnFlag::SpeedIncreased, 4, Capability::Speed),
        (
            TurnFlag::PlayedFromElsewhere,
            5,
            Capability::PlayedFromElsewhere,
        ),
        (TurnFlag::NonlandLeft, 6, Capability::NonlandLeft),
        (TurnFlag::SpellWarped, 7, Capability::SpellsWarped),
        (TurnFlag::PlayedFromExile, 8, Capability::PlayedFromExile),
        (TurnFlag::Surveiled, 9, Capability::Surveiled),
        (TurnFlag::BeganEmptyHanded, 10, Capability::BeganEmptyHanded),
        (TurnFlag::Scried, 11, Capability::Scried),
        (TurnFlag::BeganAsMonarch, 12, Capability::BeganAsMonarch),
    ];
    for (flag, bit, capability) in flags {
        assert_eq!(flag as u16, bit, "{flag:?}");
        assert_eq!(flag.capability(), capability, "{flag:?}");
    }

    for (index, &count) in COUNTS.iter().enumerate() {
        assert_eq!(count as usize, index, "{count:?}");
    }
    assert_eq!(Count::ALL.len(), COUNTS.len());
    assert_eq!(TALLY_PLACES, 2 * Count::ALL.len());
    assert_eq!(SMALL_PLACES, 5);
    assert_eq!(size_of::<crate::trackers::Trackers<Small>>(), 128);
}

/// A duration stays in one byte, so that a continuous effect entry stays 24 bytes.
fn durations() {
    assert_eq!(size_of::<Duration>(), 1);
    assert_eq!(size_of::<ContinuousEffect<Small>>(), 24);
}

/// The bytes a value's `Hash` writes.
fn hashed(value: &impl Hash) -> Vec<u8> {
    struct Bytes(Vec<u8>);
    impl Hasher for Bytes {
        fn finish(&self) -> u64 {
            0
        }
        fn write(&mut self, bytes: &[u8]) {
            self.0.extend_from_slice(bytes);
        }
    }
    let mut bytes = Bytes(Vec::new());
    value.hash(&mut bytes);
    bytes.0
}

/// The casting values M5's mechanisms share: granted retrace, the one cast with both the free
/// and the granted-escape bits, and a permission's plotted or foretold status, which a
/// permission without one doesn't hash.
fn casting_values() {
    let retrace = Castings::GRANTED_RETRACE;
    assert!(retrace.retraces() && !retrace.is_free() && !retrace.escapes());
    assert!(Castings::FREE.is_free() && !Castings::FREE.retraces());
    assert!(Castings::ESCAPE.escapes() && !Castings::ESCAPE.retraces());
    assert_eq!(
        retrace.bits(),
        Castings::FREE.bits() | Castings::ESCAPE.bits()
    );

    // The granted mayhem has a bit of its own, below the two that saved scenarios hold.
    let mayhem = Castings::GRANTED_MAYHEM;
    assert!(mayhem.has_granted_mayhem() && !mayhem.is_free() && !mayhem.escapes());
    assert!(!mayhem.retraces() && !retrace.has_granted_mayhem());
    assert_eq!(
        (
            mayhem.bits(),
            Castings::FREE.bits(),
            Castings::ESCAPE.bits()
        ),
        (1 << 5, 1 << 6, 1 << 7)
    );
    assert_eq!(Castings::GRANTED_HARMONIZE.bits(), 1 << 4);

    // A cast paid with a discard is the one with the bits of a free cast and a granted harmonize.
    let (discard, harmonize) = (Castings::DISCARD_INSTEAD, Castings::GRANTED_HARMONIZE);
    assert!(discard.discards_instead() && !harmonize.discards_instead());
    assert!(!discard.has_granted_harmonize() && !discard.is_free());
    assert_eq!(discard.bits(), Castings::FREE.bits() | harmonize.bits());

    // A granted emerge has the bits of a granted retrace and a granted harmonize.
    let emerge = Castings::GRANTED_EMERGE;
    assert!(emerge.has_granted_emerge() && !emerge.is_free() && !emerge.retraces());
    assert_eq!(emerge.granted_keyed(), None);
    assert_eq!(emerge.bits(), retrace.bits() | harmonize.bits());

    let plain = Permission::<Small>::new(Seat::P1);
    assert_eq!(plain.status, PermitStatus::None);
    let before = (
        plain.player,
        plain.increase,
        plain.on_adventure(),
        plain.replacement,
    );
    assert_eq!(hashed(&plain), hashed(&before));
    for status in [PermitStatus::Plotted, PermitStatus::Foretold] {
        assert_ne!(hashed(&Permission { status, ..plain }), hashed(&plain));
    }
}

#[test]
fn format_hashes_keep_the_original_table_bytes() {
    for (format, byte) in [
        (Format::CONSTRUCTED, 0),
        (SHARED_ZONES_FORMAT, 1),
        (COMMANDER_FORMAT, 2),
    ] {
        assert_eq!(hashed(&Format::new(format.rules())), [byte]);
    }
    let custom = |life| {
        Format::new(FormatRules {
            starting_life: StartingLife::Each(life),
            ..Format::CONSTRUCTED.rules()
        })
    };
    assert_ne!(hashed(&custom(24)), hashed(&custom(25)));
}

#[test]
fn format_fit_uses_the_dealt_seats_and_roles() {
    let format = Format::new(FormatRules {
        seats: SeatRange { min: 2, max: 3 },
        starting_life: StartingLife::Each(25),
        decks: DeckRoles::Library,
        maximum_sideboard: 0,
        ..Format::CONSTRUCTED.rules()
    });
    let two = GameTable::new(format, &super::TABLE, [&[], &[]]).unwrap();
    let state = State::new(&two, 0, Profile::EXACT).unwrap();
    assert_eq!(state.player(Seat::P0).life(), 25);
    assert!(!state.shares_zones());
    assert_eq!(
        GameTable::with_sideboards(format, &super::TABLE, [&[], &[]], [&[(1, "Alpha")], &[]]).err(),
        Some(TableError::SideboardTooLarge {
            player: Seat::P0,
            count: 1
        }),
    );
    let three = GameTable::for_seats(format, &super::TABLE, &[&[], &[], &[]], &[]).unwrap();
    assert_eq!(
        State::new(&three, 0, Profile::EXACT).err(),
        Some(Misfit::TooManySeats { seats: 3, room: 2 })
    );
    assert!(State::<Large>::deal(&three, 0, Profile::EXACT).is_ok());
    assert_eq!(
        GameTable::for_seats(format, &super::TABLE, &[&[], &[], &[], &[]], &[]).err(),
        Some(TableError::Seats { count: 4 }),
    );

    let leaders = Format::new(FormatRules {
        commander_damage: Some(15),
        ..COMMANDER_FORMAT.rules()
    });
    let table = GameTable::with_commanders(
        leaders,
        &super::TABLE,
        &[&[], &[]],
        &[&[(1, "Alpha")], &[(1, "Beta")]],
        &[],
    )
    .unwrap();
    assert_eq!(
        State::new(&table, 0, Profile::EXACT).err(),
        Some(Misfit::Commanders)
    );
    let large = State::<Large>::deal(&table, 0, Profile::EXACT).unwrap();
    assert_eq!(large.fits::<Small>(&table), Err(Misfit::Commanders));
}

#[test]
fn format_fit_checks_the_last_shared_slot() {
    let table =
        |n| GameTable::new(SHARED_ZONES_FORMAT, &super::TABLE, [&[(n, "Alpha")], &[]]).unwrap();
    let limit = u8::try_from(Slot::SHARED_DECK_SLOTS).unwrap();
    let exact = table(limit);
    let small = State::new(&exact, 0, Profile::EXACT).unwrap();
    assert!(small.shares_zones());
    assert_eq!(small.library(Seat::P0).len(), Slot::SHARED_DECK_SLOTS);
    let larger = table(limit + 1);
    assert_eq!(
        State::new(&larger, 0, Profile::EXACT).err(),
        Some(Misfit::DeckTooLarge {
            player: Seat::P0,
            cards: Slot::SHARED_DECK_SLOTS + 1,
            slots: Slot::SHARED_DECK_SLOTS,
        })
    );
    let large = State::<Large>::deal(&larger, 0, Profile::EXACT).unwrap();
    assert!(matches!(
        large.fits::<Small>(&larger),
        Err(Misfit::DeckTooLarge { .. })
    ));
}
