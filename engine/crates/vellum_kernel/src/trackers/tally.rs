//! Reading a vocabulary tally ([`vellum_card::Tally`]) of a player: the count the Trackers
//! store keeps at the place the game's table gives it, or the turn flag it is kept as.
//!
//! Implements: none. Reads the per-turn counts that `vellum_card`'s `Amount::Tally` names.

use vellum_card::{Comparison, ManaColor, Players, Span, Tally};

use super::{Count, Tallies, TurnFlag};
use crate::effects::Subject;
use crate::ids::Seat;
use crate::layout::{Layout, Number as _};
use crate::player_set::PlayerSet;
use crate::seating::Seating as _;
use crate::state::State;
use crate::table::GameTable;

impl Count {
    /// The count that keeps `tally`, or `None` for a tally kept as a flag
    /// ([`TurnFlag::of_tally`]) or by its filter ([`State::entered_matching`],
    /// [`State::casts_matching`], [`State::sacrificed_matching`], [`State::moves_matching`],
    /// [`State::greatest_cast`]), its kind of counter ([`State::counters_removed`]), its die result
    /// ([`State::rolled_value`]) or a name
    /// ([`State::combat_victim`]).
    #[inline]
    pub const fn of_tally(tally: Tally) -> Option<Count> {
        match tally {
            Tally::SpellsCast => Some(Count::SpellsCast),
            Tally::CardsDrawn => Some(Count::CardsDrawn),
            Tally::AttackersDeclared => Some(Count::AttackersDeclared),
            Tally::LifeLost => Some(Count::LifeLost),
            Tally::LifeGained => Some(Count::LifeGained),
            Tally::CreaturesDied => Some(Count::CreaturesDied),
            Tally::Descended => Some(Count::Descended),
            Tally::Crimes => Some(Count::Crimes),
            Tally::ManaSpentOnSpells => Some(Count::ManaSpentOnSpells),
            Tally::PermanentsSacrificed => Some(Count::PermanentsSacrificed),
            Tally::LandsEntered => Some(Count::LandsEntered),
            Tally::CardsDiscarded => Some(Count::CardsDiscarded),
            Tally::CreaturesEntered => Some(Count::CreaturesEntered),
            Tally::ArtifactsEntered => Some(Count::ArtifactsEntered),
            Tally::CombatDamageTaken => Some(Count::CombatDamageTaken),
            Tally::CardsLeftGraveyard => Some(Count::CardsLeftGraveyard),
            Tally::ExhaustActivations => Some(Count::ExhaustActivations),
            Tally::PlaneswalkerLoyaltyActivations => Some(Count::PlaneswalkerLoyaltyActivations),
            Tally::GraveyardActivations => Some(Count::GraveyardActivations),
            Tally::CreaturesExiled => Some(Count::CreaturesExiled),
            Tally::CreaturesLeft => Some(Count::CreaturesLeft),
            Tally::CardsPutIntoExile => Some(Count::CardsPutIntoExile),
            Tally::SpellsCastFromHand => Some(Count::SpellsCastFromHand),
            Tally::InstantsAndSorceriesCast => Some(Count::InstantsAndSorceriesCast),
            Tally::NoncombatDamage(color) => Count::noncombat_damage(color),
            Tally::DamageSources => Some(Count::DamageSources),
            Tally::CreaturesAttacked => Some(Count::CreaturesAttacked),
            Tally::EnergyPaidOrLost => Some(Count::EnergyPaidOrLost),
            Tally::CountersPutOnYourPermanents(None) => Some(Count::CountersPut),
            // The definition check refuses a kind but +1/+1.
            Tally::CountersPutOnYourPermanents(Some(_)) => Some(Count::PlusOneCountersPut),
            Tally::DamageTaken => Some(Count::DamageTaken),
            Tally::NoncombatDamageTaken => Some(Count::NoncombatDamageTaken),
            // The definition check refuses a kind but +1/+1.
            Tally::PutCounterOnCreature(_) => Some(Count::PlusOnePutOnCreatures),
            Tally::PlusOnePlacedOnOwnCreatures => Some(Count::PlusOnePutOnOwnCreatures),
            Tally::SearchedLibrary => Some(Count::LibrarySearches),
            Tally::NoncreatureDestroyedByOpponent => Some(Count::NoncreaturesDestroyedByOpponents),
            Tally::CreatureSpellCounteredByOpponent => {
                Some(Count::CreatureSpellsCounteredByOpponents)
            }
            Tally::DistinctCreaturesDealtDamageTo => Some(Count::CreaturesDealingDamage),
            // One bit for each player, which `State::tallied` counts.
            Tally::OpponentsAttacked => Some(Count::AttackedPlayersThemselves),
            Tally::DilemmasFaced => Some(Count::DilemmasFaced),
            Tally::CardsCycled => Some(Count::CardsCycled),
            Tally::DiceRolled => Some(Count::DiceRolled),
            Tally::AttractionsVisited => Some(Count::AttractionsVisited),
            Tally::LandsTappedForMana => Some(Count::LandsTappedForMana),
            Tally::GuessesAndPiles => Some(Count::GuessesAndPiles),
            Tally::SpellsCastManaValue => Some(Count::SpellsCastManaValue),
            // One bit for each card type, which `State::tallied` counts.
            Tally::SpellCardTypes => Some(Count::SpellTypesCast),
            Tally::TokensCreated => Some(Count::TokensMade),
            // One bit for each card type, which `State::tallied` counts.
            Tally::SacrificedTypes => Some(Count::SacrificedTypes),
            Tally::PutNontoken => Some(Count::NontokensPut),
            Tally::PermanentsLeft
            | Tally::NonlandsLeft
            | Tally::SpellsWarped
            | Tally::DealtDamage
            | Tally::PlayedFromElsewhere
            | Tally::PlayedFromExile
            | Tally::Surveiled
            | Tally::Scried
            | Tally::EnteredMatching(_)
            | Tally::ZoneMoves(_)
            | Tally::CountersRemoved(_)
            | Tally::RolledValue(_)
            | Tally::SpellsCastMatching(_)
            | Tally::GreatestCastManaValue(_)
            | Tally::PowerDied(_)
            | Tally::SacrificedMatching(_)
            | Tally::CreatedMatching(_)
            | Tally::SpellsPaidFrom(_)
            | Tally::CombatSourcesToPlayers
            | Tally::DamageTakenFrom(_)
            | Tally::CombatVictimsByName(_) => None,
        }
    }
}

impl Tallies {
    /// Whether a card of the game reads who put a permanent onto the battlefield
    /// ([`Count::NontokensPut`]), so that each move there names that player: one load of the table.
    #[inline]
    pub const fn notes_putters(&self) -> bool {
        self.place(Count::NontokensPut, Span::ThisTurn).is_some()
    }
}

impl Count {
    /// The count of the noncombat damage dealt by sources of `color`, or `None` for colorless,
    /// which is no color (see [CR 105.1]): "There are five colors in the Magic game: white, blue,
    /// black, red, and green."
    ///
    /// [CR 105.1]: https://yawgatog.com/resources/magic-rules/#R1051
    #[inline]
    pub const fn noncombat_damage(color: ManaColor) -> Option<Count> {
        match color {
            ManaColor::White => Some(Count::NoncombatDamageWhite),
            ManaColor::Blue => Some(Count::NoncombatDamageBlue),
            ManaColor::Black => Some(Count::NoncombatDamageBlack),
            ManaColor::Red => Some(Count::NoncombatDamageRed),
            ManaColor::Green => Some(Count::NoncombatDamageGreen),
            ManaColor::Colorless => None,
        }
    }
}

impl TurnFlag {
    /// The flag that says whether `tally` happened this turn, where one is kept: the kinds
    /// kept only as yes or no, and whether the player gained life at all.
    #[inline]
    pub const fn of_tally(tally: Tally) -> Option<TurnFlag> {
        match tally {
            Tally::PermanentsLeft => Some(TurnFlag::LeftBattlefield),
            Tally::NonlandsLeft => Some(TurnFlag::NonlandLeft),
            Tally::SpellsWarped => Some(TurnFlag::SpellWarped),
            Tally::DealtDamage => Some(TurnFlag::DealtDamage),
            Tally::LifeGained => Some(TurnFlag::LifeGained),
            Tally::PlayedFromElsewhere => Some(TurnFlag::PlayedFromElsewhere),
            Tally::PlayedFromExile => Some(TurnFlag::PlayedFromExile),
            Tally::Surveiled => Some(TurnFlag::Surveiled),
            Tally::Scried => Some(TurnFlag::Scried),
            Tally::SpellsCast
            | Tally::CardsDrawn
            | Tally::AttackersDeclared
            | Tally::LifeLost
            | Tally::CreaturesDied
            | Tally::Descended
            | Tally::Crimes
            | Tally::ManaSpentOnSpells
            | Tally::PermanentsSacrificed
            | Tally::CreaturesExiled
            | Tally::CreaturesLeft
            | Tally::CardsPutIntoExile
            | Tally::LandsEntered
            | Tally::CardsDiscarded
            | Tally::CardsLeftGraveyard
            | Tally::ArtifactsEntered
            | Tally::CombatDamageTaken
            | Tally::NoncombatDamageTaken
            | Tally::NoncombatDamage(_)
            | Tally::ExhaustActivations
            | Tally::PlaneswalkerLoyaltyActivations
            | Tally::GraveyardActivations
            | Tally::CreaturesEntered
            | Tally::SpellsCastFromHand
            | Tally::InstantsAndSorceriesCast
            | Tally::EnteredMatching(_)
            | Tally::DamageSources
            | Tally::CreaturesAttacked
            | Tally::EnergyPaidOrLost
            | Tally::CountersPutOnYourPermanents(_)
            | Tally::DamageTaken
            | Tally::PutCounterOnCreature(_)
            | Tally::PlusOnePlacedOnOwnCreatures
            | Tally::SearchedLibrary
            | Tally::NoncreatureDestroyedByOpponent
            | Tally::CreatureSpellCounteredByOpponent
            | Tally::DistinctCreaturesDealtDamageTo
            | Tally::OpponentsAttacked
            | Tally::DilemmasFaced
            | Tally::CardsCycled
            | Tally::DiceRolled
            | Tally::AttractionsVisited
            | Tally::LandsTappedForMana
            | Tally::GuessesAndPiles
            | Tally::SpellsCastManaValue
            | Tally::SpellCardTypes
            | Tally::SacrificedTypes
            | Tally::TokensCreated
            | Tally::PutNontoken
            | Tally::ZoneMoves(_)
            | Tally::CountersRemoved(_)
            | Tally::RolledValue(_)
            | Tally::SpellsCastMatching(_)
            | Tally::GreatestCastManaValue(_)
            | Tally::PowerDied(_)
            | Tally::SacrificedMatching(_)
            | Tally::CreatedMatching(_)
            | Tally::SpellsPaidFrom(_)
            | Tally::CombatSourcesToPlayers
            | Tally::DamageTakenFrom(_)
            | Tally::CombatVictimsByName(_) => None,
        }
    }
}

impl<L: Layout> State<L> {
    /// `player`'s `tally` of `span`: the count kept for it, or 1 or 0 for a tally kept as a
    /// flag. Zero, in a game no card of which reads it.
    pub fn tallied(&self, t: &GameTable, tally: Tally, span: Span, player: Seat) -> i64 {
        if let Tally::EnteredMatching(filter) | Tally::SpellsCastMatching(filter) = tally {
            return if span != Span::ThisTurn {
                0
            } else if let Tally::SpellsCastMatching(_) = tally {
                self.casts_matching(t, filter, player).to_i64()
            } else {
                self.entered_matching(t, filter, player).to_i64()
            };
        }
        if let Tally::SacrificedMatching(filter) = tally {
            return if span == Span::ThisTurn {
                self.sacrificed_matching(t, filter, player).to_i64()
            } else {
                0
            };
        }
        if let Tally::CreatedMatching(filter) = tally {
            return if span == Span::ThisTurn {
                self.created_matching(t, filter, player).to_i64()
            } else {
                0
            };
        }
        if let Tally::GreatestCastManaValue(filter) = tally {
            return if span == Span::ThisTurn {
                self.greatest_cast(t, filter, player).to_i64()
            } else {
                0
            };
        }
        if let Tally::PowerDied(filter) = tally {
            return if span == Span::ThisTurn {
                self.power_died(t, filter, player)
            } else {
                0
            };
        }
        if let Tally::ZoneMoves(moves) = tally {
            return if span == Span::ThisTurn {
                self.moves_matching(t, &moves, player).to_i64()
            } else {
                0
            };
        }
        if span == Span::SinceYourLastTurn {
            let count = Count::CombatDamageSinceOwnTurn;
            return self.counted(t, count, Span::ThisTurn, player).to_i64();
        }
        if span == Span::LastOwnTurn {
            return (Count::of_tally(tally).and_then(Count::of_own_last_turn)).map_or(0, |kept| {
                self.counted(t, kept, Span::ThisTurn, player).to_i64()
            });
        }
        if let Tally::CountersRemoved(kind) = tally {
            return if span == Span::ThisTurn {
                self.counters_removed(t, kind, player).to_i64()
            } else {
                0
            };
        }
        if let Tally::RolledValue(value) = tally {
            return if span == Span::ThisTurn {
                self.rolled_value(t, value, player).to_i64()
            } else {
                0
            };
        }
        if let Tally::SpellsPaidFrom(subtype) = tally {
            return if span == Span::ThisTurn {
                self.spells_paid_from(t, subtype, player).to_i64()
            } else {
                0
            };
        }
        if tally == Tally::CombatSourcesToPlayers {
            return if span == Span::ThisTurn {
                self.combat_sources_to_players(t, player).to_i64()
            } else {
                0
            };
        }
        if let Tally::CombatVictimsByName(name) = tally {
            return i64::from(span == Span::ThisGame && self.combat_victim(t, player, name));
        }
        match Count::of_tally(tally) {
            // The players attacked, one bit each. Only an opponent can be a defending player. Or
            // the card types of the spells cast or the permanents sacrificed, one bit each.
            Some(
                count @ (Count::AttackedPlayersThemselves
                | Count::SpellTypesCast
                | Count::SacrificedTypes),
            ) => {
                let kinds = self.counted(t, count, span, player).to_i64();
                i64::from(kinds.count_ones())
            }
            Some(count) => self.counted(t, count, span, player).to_i64(),
            // Of colorless sources, which the definition check refuses.
            None if matches!(tally, Tally::NoncombatDamage(_)) => 0,
            None if let Tally::DamageTakenFrom(sources) = tally => self
                .damage_from(t, Subject::Player(player), sources)
                .to_i64(),
            None => i64::from(self.tally_happened(t, tally, span, player)),
        }
    }

    /// Whether `player`'s `tally` of `span` happened at least once. A tally kept as a flag,
    /// and life gained this turn, are read from the flag ([`Tally::reads_flag`]), which the
    /// game keeps where a card asks only that.
    pub fn tally_happened(&self, t: &GameTable, tally: Tally, span: Span, player: Seat) -> bool {
        match TurnFlag::of_tally(tally) {
            Some(flag) if tally.reads_flag(span, Comparison::AtLeast, 1).is_some() => {
                self.turn_flagged(flag, player)
            }
            _ => self.tallied(t, tally, span, player) > 0,
        }
    }
}

impl<L: Layout> State<L> {
    /// `now`, the players in the game that `players` names, and for "each opponent" and "each
    /// player" those who have left too: a tally asks what players did, and see [CR 800.4i]:
    /// "If an effect requires information from the game about actions players have taken,
    /// the effect can find actions that were taken by a player who has left the game."
    ///
    /// [CR 800.4i]: https://yawgatog.com/resources/magic-rules/#R8004i
    #[inline]
    pub fn with_departed_actors(&self, players: Players, now: PlayerSet) -> PlayerSet {
        let each = matches!(players, Players::EachOpponent | Players::EachPlayer);
        if each && self.has_departures() {
            now.union(self.seating.left())
        } else {
            now
        }
    }

    /// The players a static ability's tally names, for the controller `you` of its permanent:
    /// "you", each opponent or each player, the only ones the layers read
    /// ([`crate::static_ability`]).
    pub(super) fn tally_players(&self, you: Seat, players: Players) -> PlayerSet {
        match players {
            Players::You => PlayerSet::only(you),
            Players::EachOpponent => self.opponents_of(you),
            Players::EachPlayer
            | Players::Target(_)
            | Players::YouAndTarget(_)
            | Players::ControllerOf(_)
            | Players::OpponentsOfController(_)
            | Players::OwnerOf(_)
            | Players::Enchanted
            | Players::ThatPlayer
            | Players::DefendingPlayer
            | Players::ModeChooser
            | Players::GiftRecipient
            | Players::Chosen
            | Players::MostLife
            | Players::NotedInDraft(_)
            | Players::LeastLife
            | Players::EachTeammate
            | Players::Who(..)
            | Players::SubgameNonwinners
            | Players::ClashOpponent
            | Players::RightOfController
            | Players::NextSeated(..)
            | Players::OneOfChosen
            | Players::OtherChosen
            | Players::WhoChose(_)
            | Players::ChosenForCost
            | Players::YouAndChosen
            | Players::YouAndThatPlayer
            | Players::YouAndDefendingPlayer
            | Players::YouAndAttacked
            | Players::Unable
            | Players::OpponentsUnable
            | Players::SacrificedThisWay
            | Players::AttackedThisTurn
            | Players::ControllerWhenBlockedBy { .. }
            | Players::LostLifeThisTurn
            | Players::TargetOrController(_)
            | Players::DamagedOpponents
            | Players::VotingWithYou(_)
            | Players::YouAnd(_)
            | Players::DamagedThisWay
            | Players::Unpaid
            | Players::HighestRollers
            | Players::WithNumber(_)
            | Players::DidntDiscard(_)
            | Players::DidntDiscardCount { .. }
            | Players::DealtCombatDamageByThisThisTurn
            | Players::AttackedByThisTurn(_)
            | Players::OpponentsWhoAttackedYou
            | Players::OpponentsWho(_)
            | Players::OpponentsControllingMore(_)
            | Players::ControllingMostPermanents
            | Players::EachOther(_) => self.players(),
        }
    }

    /// Whether any of `players` cast a spell this turn that `filter` accepted as it became cast,
    /// for a static ability of a permanent `you` control as its layer applies: "as long as you've
    /// cast an instant or sorcery spell this turn".
    pub fn cast_spell_kind_for(
        &self,
        t: &GameTable,
        you: Seat,
        players: Players,
        filter: &vellum_card::Filter,
    ) -> bool {
        let named = self.tally_players(you, players);
        (self.with_departed_actors(players, named).in_seat_order())
            .any(|player| self.cast_spell_kind(t, filter, player))
    }

    /// `tally` of `span` summed over `players`, for a static ability of a permanent `you`
    /// control as its layer applies: "+X/+0, where X is the life you've lost this turn".
    pub fn tally_for(
        &self,
        t: &GameTable,
        you: Seat,
        players: Players,
        tally: Tally,
        span: Span,
    ) -> i64 {
        let named = self.tally_players(you, players);
        (self.with_departed_actors(players, named).in_seat_order())
            .map(|player| self.tallied(t, tally, span, player))
            .fold(0, i64::saturating_add)
    }

    /// Whether `tally` of `span` happened for any of `players`, as [`State::tally_for`] reads
    /// them: "as long as you've committed a crime this turn".
    pub fn tally_happened_for(
        &self,
        t: &GameTable,
        you: Seat,
        players: Players,
        tally: Tally,
        span: Span,
    ) -> bool {
        let named = self.tally_players(you, players);
        (self.with_departed_actors(players, named).in_seat_order())
            .any(|player| self.tally_happened(t, tally, span, player))
    }

    /// Subtracts `by` from `player`'s `count` for the turn, undoing a [`State::count_by`] of an
    /// unfinished cast or ability that was taken back.
    #[cold]
    #[inline(never)]
    pub(crate) fn uncount_by(&mut self, t: &GameTable, count: Count, player: Seat, by: L::Count) {
        if let Some(place) = t.tally_place(count, Span::ThisTurn) {
            let row = self.trackers.counts[player.index()].as_mut();
            if let Some(n) = row.get_mut(usize::from(place)) {
                *n = n.checked_sub(by).unwrap_or(L::Count::ZERO);
                self.tally_changed(t);
            }
        }
    }
}
