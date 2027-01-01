//! Reading [`Players`] expressions against a [`Scene`].
//!
//! Implements: CR 109.5

use vellum_card::{
    Amount, Condition, NumberRank, Objects, PlayerDamage, Players, Span, SpecIx, TriggerEvent,
};
use vellum_kernel::chosen::ChosenValue;
use vellum_kernel::static_ability::graveyards_with;
use vellum_kernel::trackers::Count;
use vellum_kernel::{Number as _, UnsignedNumber as _};

use super::Scene;
use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::ids::Seat;
use crate::layout::{Layout, TargetRow as _};
use crate::state::{LastKnown, ObjectRef, State, TriggerInfo, TriggeredAbility, Zone, ZoneKey};
use crate::table::GameTable;

/// Evaluates `players` for a static ability of the permanent in `slot` with `attacked`, if given,
/// as [`Players::DefendingPlayer`] (see [CR 508.1c], see [CR 508.5]).
///
/// [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
/// [CR 508.5]: https://yawgatog.com/resources/magic-rules/#R5085
#[cold]
#[inline(never)]
pub(crate) fn static_players_against<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    players: Players,
    attacked: Option<Seat>,
) -> PlayerSet {
    let (card, face) = s.definition(slot).record(t);
    let mut subject = super::super::ability_of(
        s,
        slot,
        card,
        face,
        TriggeredAbility::own(vellum_card::AbilityIx::new(0)),
    );
    if let Some(player) = attacked {
        subject.info = TriggerInfo::new(
            subject.of.source,
            player,
            <L::Count as vellum_kernel::Number>::ZERO,
        );
    }
    super::super::without_resolution(s, t, &subject, None, |scene| scene.players(players))
}

impl<L: Layout> Scene<'_, L> {
    /// The owners of `objects` as a shuffle of them asks, which include the owner of one that
    /// has left (see CR 701.24c): "If an effect would cause a player to shuffle one or more
    /// specific objects into a library, that library is shuffled even if none of those objects
    /// are in the zone they're expected to be in". A card's owner is the same wherever it went.
    pub(crate) fn owners_to_shuffle(&self, objects: Objects) -> PlayerSet {
        if let Objects::And(first, second) = objects {
            let mut who = self.owners_to_shuffle(*first);
            for player in self
                .s
                .players_in_turn_order(self.owners_to_shuffle(*second))
            {
                who.insert(player);
            }
            return who;
        }
        let gone = if matches!(objects, Objects::This) && self.source().is_none() {
            self.subject.of.source
        } else if matches!(objects, Objects::AttachedTo) && self.objects(objects).is_empty() {
            self.departed_host().map(LastKnown::object)
        } else {
            None
        };
        let mut who = self.players(Players::OwnerOf(objects));
        if let Some(owner) = gone.and_then(|gone| self.owner_of_gone(gone)) {
            who.insert(owner);
        }
        who
    }

    /// The defending player of the ability's attacking creature (see [CR 508.5]): "the defending
    /// player it's referring to is the player that creature is attacking, the controller of the
    /// planeswalker that creature is attacking". A trigger on one creature's attack or block
    /// recorded that player as it triggered, with the creature, or with the group of creatures
    /// that attack one player. A static ability's condition is
    /// read with no object: of the player its creature attacks now, or of nobody while it
    /// attacks no player.
    ///
    /// [CR 508.5]: https://yawgatog.com/resources/magic-rules/#R5085
    fn defending_player(&self) -> PlayerSet {
        if self.registers.each_attacks {
            return (self.registers.each)
                .and_then(|attacker| self.s.defending_player(attacker))
                .map_or(PlayerSet::NOBODY, PlayerSet::only);
        }
        if self.subject.info.object.is_some() || self.subject.info.carries_group() {
            return PlayerSet::only(self.event_player());
        }
        self.source()
            .and_then(|source| self.s.defending_player(source.slot))
            .map_or(PlayerSet::NOBODY, PlayerSet::only)
    }

    /// The owners of `objects` (see CR 108.3): "The owner of a card in the game is the player who
    /// started the game with it in their deck." A slot keeps its owner through every move. A card in
    /// a shared library or graveyard has none, and "its owner" there is the player who performs the
    /// instruction.
    fn owners(&self, objects: Objects) -> PlayerSet {
        let owner = |s| self.s.object(s).owner().unwrap_or_else(|| self.taker());
        let mut who =
            self.objects(objects)
                .one_per_stack()
                .fold(PlayerSet::NOBODY, |mut who, s| {
                    who.insert(owner(s));
                    who
                });
        if let Objects::Target(spec) = objects {
            for (place, target) in self.targets(spec) {
                let Some(object) = target.as_object() else {
                    continue;
                };
                // One the effect has moved is owned by who owned it before, though a
                // shared library or graveyard it went to left it no owner.
                let before = (self.registers.noted.contains(place) && !self.s.is_current(object))
                    .then(|| self.registers.known.as_slice()[place.index()].owner)
                    .flatten();
                who.insert(before.unwrap_or_else(|| owner(object.slot)));
            }
        }
        // "When this creature dies, its owner ..." asks of the permanent that left.
        if matches!(objects, Objects::This)
            && who.is_empty()
            && self.source().is_none()
            && let Some(gone) = self.subject.of.source
            && let Some(owner) = self.owner_of_gone(gone)
        {
            who.insert(owner);
        }
        if matches!(objects, Objects::TriggeredOn | Objects::TriggeredOnIn(_))
            && who.is_empty()
            && let Some(gone) = self.subject.info.object
            && let Some(owner) = self.owner_of_gone(gone)
        {
            who.insert(owner);
        }
        // "This artifact's owner" once it has left (see CR 608.2h).
        if matches!(objects, Objects::This)
            && who.is_empty()
            && self.source().is_none()
            && let Some(gone) = self.subject.of.source
            && let Some(owner) = self.owner_of_gone(gone)
        {
            who.insert(owner);
        }
        who
    }

    /// "Its owner" of the object the ability triggered on once it is no longer where the ability
    /// looks for it, as a countered spell or a card exiled from the graveyard: a card's owner is
    /// the same wherever it went (see CR 108.3). A token that ceased to exist (see CR 704.5d) has
    /// left its slot, so its owner is read from the row kept as it left the battlefield.
    #[cold]
    #[inline(never)]
    fn owner_of_gone(&self, gone: ObjectRef<L>) -> Option<Seat> {
        if let Some(owner) = self.s.last_known(gone).and_then(LastKnown::token_owner) {
            return Some(owner);
        }
        let now = self.s.object(gone.slot);
        if now.is_token() || now.zone() == Zone::Nowhere {
            return None;
        }
        // A card in a shared library or graveyard has no owner, and "its owner" there is the
        // player who performs the instruction.
        Some(now.owner().unwrap_or_else(|| self.taker()))
    }

    /// The row kept of the permanent the ability triggered on as it left the battlefield
    /// (see CR 608.2h): "if it’s no longer in that zone ... the effect uses the object’s last
    /// known information." An ability that carries a group names no one permanent.
    #[cold]
    #[inline(never)]
    fn departed_triggering(&self) -> Option<&LastKnown<L>> {
        let object = self.subject.info.object?;
        if self.s.is_present(object) || self.subject.info.carries_group() {
            return None;
        }
        self.s.last_known(object)
    }

    /// The initially legal targets that are still present or whose information an earlier
    /// instruction kept as it moved them. An effect may still use information about each
    /// target to find who creates a token (see CR 608.2h): "the effect uses the object's
    /// last known information."
    #[cold]
    #[inline(never)]
    pub(in crate::interpret) fn targets_with_last_known(&self, spec: SpecIx) -> Bitboard<L::Slot> {
        self.targets(spec)
            .filter_map(|(place, target)| {
                let object = target.as_object()?;
                (self.s.is_current(object) || self.registers.noted.contains(place))
                    .then_some(object.slot)
            })
            .collect()
    }

    /// The controllers of the permanents that the spell of a cast trigger targets, "their
    /// controllers" of [`Objects::Carried`], or `None` for any other ability. A targeted
    /// permanent that has left the battlefield is read from the row kept as it left
    /// (see [CR 608.2h]): "the effect uses the object's last known information."
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    #[cold]
    #[inline(never)]
    fn cast_target_controllers(&self) -> Option<PlayerSet> {
        let trigger = crate::stack::trigger::ability(self.t, &self.subject.of).trigger()?;
        if !trigger.reads_targets_of_a_cast() {
            return None;
        }
        let mut who = PlayerSet::NOBODY;
        let spell = self.subject.info.object?;
        for object in crate::stack::trigger::spell_targets::of(self.s, spell) {
            // A phased-out permanent is still the same object (see CR 702.26d), and is read from
            // the row kept as it phased out, or as it is if none was.
            if let Some(row) = (self.s.last_known(object)).filter(|_| !self.s.is_present(object)) {
                who.insert(row.derived.controller);
            } else if self.s.is_current(object) {
                who.insert(self.controller_now(object.slot));
            }
        }
        Some(who)
    }

    /// The controllers of `objects` (see CR 109.5): "The words 'you' and 'your' on an object
    /// refer to the object's controller".
    fn controllers(&self, objects: Objects) -> PlayerSet {
        // An Aura's "enchanted creature dies" also names the new card in the graveyard,
        // which has no controller but its owner, so the dead permanent is read first.
        if objects == Objects::TriggeredOn
            && let Some(row) = self.departed_triggering()
        {
            return PlayerSet::only(row.derived.controller);
        }
        // "Another opponent" than the one whose permanent the spell targets, though it has
        // left since (see CR 608.2h).
        if objects == Objects::Carried
            && let Some(targeted) = self.cast_target_controllers()
        {
            return targeted;
        }
        // "That land's controller", once the land the source was attached to has left: as it
        // last was (see CR 608.2h).
        if objects == Objects::AttachedTo
            && self.objects(objects).is_empty()
            && let Some(host) = self.departed_host()
        {
            return PlayerSet::only(host.derived.controller);
        }
        let moved = objects == Objects::Those;
        let mut who =
            self.objects(objects)
                .one_per_stack()
                .fold(PlayerSet::NOBODY, |mut who, s| {
                    who.insert(if objects == Objects::Each {
                        self.last_controller(s)
                    } else {
                        self.controller(s, moved)
                    });
                    who
                });
        // See CR 608.2h: "if it’s no longer in that zone ... the effect uses the
        // object’s last known information." A permanent the ability triggered on
        // that has left the battlefield is read from the row kept as it left
        // (`look_back::keep_triggering_objects`). A becomes-target-of-a-spell trigger
        // remembers that spell's controller even if the spell has been countered.
        // An ability on the stack the trigger recorded is controlled by the player
        // the trigger recorded (see CR 113.8).
        if objects == Objects::TriggeredOn && self.subject.info.stack_entry().is_some() {
            who.insert(self.subject.info.player());
        }
        if who == PlayerSet::NOBODY
            && objects == Objects::TriggeredOn
            && let Some(object) = self.subject.info.object
        {
            if let Some(row) = self.s.last_known(object) {
                who.insert(row.derived.controller);
                return who;
            }
            let ability = crate::stack::trigger::ability(self.t, &self.subject.of);
            // "That source's controller": a source that was never a permanent, as a spell,
            // has no row, and its controller is who controlled it as it dealt the damage.
            if ability.trigger().is_some_and(|trigger| {
                trigger.event.records_what_targeted()
                    || matches!(
                        trigger.event,
                        TriggerEvent::IsDealtDamage { to, .. }
                            if to.names_the_sources_controller()
                    )
            }) {
                who.insert(self.subject.info.player());
            }
        }
        // What granted the ability may have left, as the Aura whose "controller
        // sacrifices it and draws a card": the player still draws.
        if objects == Objects::Granter
            && who == PlayerSet::NOBODY
            && let Some(row) = (self.paid_object()).and_then(|it| self.s.last_known(it))
        {
            who.insert(row.derived.controller);
        }
        // "This creature's controller", once it has left with its ability on the stack: the player
        // who last controlled it, who need not be the one who activated the ability.
        if objects == Objects::This
            && who == PlayerSet::NOBODY
            && let Some(row) = (self.subject.of.source).and_then(|it| self.s.last_known(it))
        {
            who.insert(row.derived.controller);
        }
        // "Enchanted permanent's controller", once that permanent has left: the player
        // who last controlled it, who may not own it, and also a token's.
        if objects == Objects::AttachedTo
            && who == PlayerSet::NOBODY
            && let Some(row) = self.departed_host()
        {
            who.insert(row.derived.controller);
        }
        for known in self.moved(objects) {
            who.insert(known.controller);
        }
        // An ability on the stack is controlled by whoever activated it or controlled its
        // source as it triggered (see CR 113.8), countered or not.
        if let Objects::Target(spec) = objects {
            for (place, _) in self.targets(spec) {
                for &(of, controller) in &self.registers.ability_controllers {
                    if of == place {
                        who.insert(controller);
                    }
                }
            }
        }
        who
    }

    /// The players `players` names.
    pub(crate) fn players(&self, players: Players) -> PlayerSet {
        match players {
            // CR 109.5: "The words 'you' and 'your' on an object refer to the object's
            // controller".
            Players::You => PlayerSet::only(self.you()),
            // See CR 102.2: "In a two-player game, a player's opponent is the other player."
            Players::EachOpponent => self.s.opponents_of(self.you()),
            // See CR 102.1: "A player is one of the people in the game."
            Players::EachPlayer => self.s.players(),
            // See CR 102.3: "a player's teammates are the other players on their team".
            Players::EachTeammate => self.s.teammates_of(self.you()),
            // See CR 303.4b: "The object or player an Aura is attached to is called enchanted."
            Players::DefendingPlayer => self.defending_player(),
            // See CR 702.174d: "The chosen player", the opponent the spell, or the permanent it
            // became, remembers being promised the gift. Nobody where none was promised.
            Players::GiftRecipient => self
                .source()
                .filter(|&source| self.s.is_current(source))
                .and_then(|source| self.s.gift_to(source.slot))
                .map_or(PlayerSet::NOBODY, PlayerSet::only),
            // "That player" of a mode an opponent chose, whom the spell remembers. Nobody once they
            // have left the game.
            Players::ModeChooser => self
                .source()
                .filter(|&source| self.s.is_current(source))
                .and_then(|source| self.s.chosen_player(source.slot))
                .map_or(PlayerSet::NOBODY, PlayerSet::only),
            // "The chosen player": the one this resolution chose, else the one the source
            // chose as it entered (see CR 614.12a: "that choice is made before the permanent
            // enters the battlefield"), even one that has left since (see CR 608.2h). A chosen player who has left the game is nobody.
            Players::Chosen => match self.registers.chosen.and_then(ChosenValue::player) {
                Some(seat) if self.s.players().contains(seat) => PlayerSet::only(seat),
                Some(_) => PlayerSet::NOBODY,
                None => (self.subject.of.source)
                    .and_then(|source| self.s.player_chosen_by(source))
                    .map_or(PlayerSet::NOBODY, PlayerSet::only),
            },
            // Read only as the generic mana of a cost is worked out, for one opponent at a time.
            Players::ChosenForCost => (self.registers.chosen.and_then(ChosenValue::player))
                .map_or(PlayerSet::NOBODY, PlayerSet::only),
            Players::YouAndChosen => self
                .players(Players::You)
                .union(self.players(Players::Chosen)),
            Players::YouAndThatPlayer => {
                PlayerSet::only(self.that_player()).union(self.players(Players::You))
            }
            Players::YouAndDefendingPlayer => {
                self.defending_player().union(self.players(Players::You))
            }
            Players::YouAndAttacked => self.recorded_attacked().union(self.players(Players::You)),
            Players::OneOfChosen => self.two_chosen(),
            // The trigger's player is the one of the two who was dealt damage.
            Players::OtherChosen => self.two_chosen().without(self.that_player()),
            // Kept by the permanent, so nobody once it has left.
            Players::WhoChose(place) => (self.source()).map_or(PlayerSet::NOBODY, |by| {
                self.s.who_chose(self.t, by.slot, place)
            }),
            Players::RightOfController => self.beside(PlayerSet::only(self.you()), false),
            Players::NextSeated(of, left) => self.beside(self.players(*of), left),
            // See CR 702.105a: "the player with the most life or tied for most life".
            Players::MostLife => self.with_life(self.s.players(), i64::max),
            Players::NotedInDraft(card) => self.s.players().filter(|seat| {
                self.t.draft_notes(self.you(), card).players & (1 << seat.index()) != 0
            }),
            Players::LeastLife => self.with_life(self.s.players(), i64::min),
            // The controller of the last such spell that dealt "you" damage, if still in the game.
            Players::Who(
                among,
                Condition::DamageHistory(PlayerDamage::ControlledLastSpell(spells)),
            ) => (self.s.last_spell_to_damage(self.t, self.you(), spells))
                .filter(|&player| self.players(*among).contains(player))
                .map_or(PlayerSet::NOBODY, PlayerSet::only),
            // Those of `players` for whom `condition` holds, read with each of them as "you".
            Players::Who(players, condition) => {
                let mut who = PlayerSet::NOBODY;
                for player in self.players(*players).in_seat_order() {
                    if self.as_player(player, |theirs| theirs.holds(condition)) {
                        who.insert(player);
                    }
                }
                who
            }
            Players::Enchanted => self
                .enchanted_player()
                .map_or(PlayerSet::NOBODY, PlayerSet::only),
            Players::Target(spec) => {
                let mut who = PlayerSet::NOBODY;
                for player in self.targets(spec).filter_map(|(_, t)| t.as_player()) {
                    who.insert(player);
                }
                who
            }
            // "You and target opponent": the controller and the chosen target player (see CR
            // 109.5, see CR 115.1).
            Players::YouAndTarget(spec) => {
                let mut who = self.players(Players::Target(spec));
                who.insert(self.you());
                who
            }
            // See CR 119.3: damage dealt to a player and life paid are life lost too, and one
            // tally holds them all.
            Players::LostLifeThisTurn => {
                let mut who = PlayerSet::NOBODY;
                for player in self.s.players().in_seat_order() {
                    if !(self
                        .s
                        .counted(self.t, Count::LifeLost, Span::ThisTurn, player))
                    .is_zero()
                    {
                        who.insert(player);
                    }
                }
                who
            }
            // See CR 508.4: a creature put onto the battlefield attacking is not in the tally.
            Players::AttackedThisTurn => (self.s.players()).filter(|player| {
                !(self.s)
                    .counted(self.t, Count::AttackersDeclared, Span::ThisTurn, player)
                    .is_zero()
            }),
            Players::ControllerWhenBlockedBy { attacker, blocker } => {
                self.controllers_when_blocked(*attacker, *blocker)
            }
            // A target is either a player or a permanent, so one of the two reads names it
            // (see CR 608.2h for a permanent that has left).
            Players::TargetOrController(spec) => {
                let mut who = self.players(Players::Target(spec));
                for player in self.controllers(Objects::Target(spec)).in_seat_order() {
                    who.insert(player);
                }
                who
            }
            // See CR 608.2h: "the effect uses the object's last known information." A target the
            // effect moved is known as it last was, and so is one of `Those` the instruction
            // moved ([`Scene::controller`]). What any other name names is read where it is.
            Players::ControllerOf(objects) => self.controllers(objects),
            Players::OpponentsOfController(objects) => {
                let mut who = PlayerSet::NOBODY;
                for controller in self.controllers(objects).in_seat_order() {
                    who = who.union(self.s.opponents_of(controller));
                }
                who
            }
            Players::OwnerOf(objects) => self.owners(objects),
            // See CR 102.1: everyone in the game, but them.
            Players::EachOther(players) => {
                let mut who = self.s.players();
                for player in self.players(*players).in_seat_order() {
                    who = who.without(player);
                }
                who
            }
            Players::SubgameNonwinners | Players::ClashOpponent => self.registers.outcome.players,
            Players::DamagedThisWay => self.registers.damaged_players,
            // Those the ability's event damaged, one that has lost the game since among them.
            Players::DamagedOpponents => self.s.carried_damaged_players(self.subject.info),
            // An opponent who has left the game since the vote is no longer one (see CR 800.4a).
            Players::VotingWithYou(with) => {
                let (you, voters) = (self.you(), self.s.opponents_of(self.you()));
                let kept = self.s.carried_voters(self.subject.info, you, with);
                voters.filter(|player| kept.contains(player))
            }
            Players::YouAnd(players) => {
                let mut who = self.players(*players);
                who.insert(self.you());
                who
            }
            // "Each opponent who can't": those the sacrifice before found nothing for.
            Players::DealtCombatDamageByThisThisTurn => self.damaged_by_source(),
            // The card table allows it of the ability's source alone.
            Players::AttackedByThisTurn(_) => self.attacked_by_source(),
            // No card says it of a resolution yet, which would read the same record.
            Players::OpponentsWhoAttackedYou => self.s.attackers_of(self.t, self.you()),
            Players::OpponentsWho(deed) => self.s.opponents_who(self.t, self.you(), deed),
            Players::OpponentsControllingMore(types) => {
                crate::continuous::layers::controlling_more(self.s, self.you(), types)
            }
            Players::ControllingMostPermanents => {
                crate::continuous::layers::controlling_most(self.s)
            }
            Players::Unable => self.registers.unable,
            // Of those after "each player", the controller is no opponent.
            Players::OpponentsUnable => {
                (self.registers.unable).intersection(self.s.opponents_of(self.you()))
            }
            Players::Unpaid => self.registers.unpaid,
            Players::HighestRollers => self.registers.highest_rollers,
            Players::WithNumber(NumberRank::Highest) => self.registers.highest_number,
            Players::WithNumber(NumberRank::NotLowest) => self.registers.not_lowest_number,
            Players::WithNumber(NumberRank::ChoseFirst) => self.registers.chose_first,
            Players::WithNumber(NumberRank::Chose(place)) => (self.registers.collected)
                .get(usize::from(place))
                .copied()
                .unwrap_or(PlayerSet::NOBODY),
            Players::WithNumber(NumberRank::NoVotes) => self.without_votes(),
            Players::DidntDiscard(filter) => self.didnt_discard(*filter, 1),
            Players::DidntDiscardCount { filter, count } => self.didnt_discard(*filter, count),
            Players::SacrificedThisWay => self.controllers_of_those(),
            // An instruction under "each player" uses that player. Otherwise a cast
            // trigger refers to the player who cast the spell (see CR 601.2a), a discard trigger
            // to the player who discarded the card, and a combat damage trigger to the recipient
            // player or the controller of the recipient planeswalker.
            Players::ThatPlayer => PlayerSet::only(self.that_player()),
        }
    }

    /// The two players the ability's source chose as it entered, even one that has left since (see
    /// CR 608.2h). One of them who has left the game is not among them.
    #[cold]
    #[inline(never)]
    fn two_chosen(&self) -> PlayerSet {
        (self.subject.of.source).map_or(PlayerSet::NOBODY, |source| {
            self.s.two_players_chosen_by(source)
        })
    }

    /// The players that a trigger on "attack one or more players" recorded in place of an amount
    /// ([`vellum_card::Trigger::records_attacked_players`]), but for those who have left the game.
    #[cold]
    #[inline(never)]
    fn recorded_attacked(&self) -> PlayerSet {
        let recorded = self.subject.info.amount.to_u64();
        (self.s.players()).filter(|player| recorded & (1 << player.index()) != 0)
    }

    /// The next player still in the game from the seat of each of `of`, to the left or to the right
    /// ([`State::seated_beside`](crate::state::State::seated_beside)).
    #[cold]
    #[inline(never)]
    fn beside(&self, of: PlayerSet, left: bool) -> PlayerSet {
        let mut beside = PlayerSet::NOBODY;
        for player in of.in_seat_order() {
            if let Some(next) = self.s.seated_beside(player, left) {
                beside.insert(next);
            }
        }
        beside
    }

    /// Read the current attachment until the Aura leaves (see CR 608.2h): "if it’s no longer
    /// in that zone ... the effect uses the object’s last known information."
    fn enchanted_player(&self) -> Option<Seat> {
        let source = self.subject.of.source?;
        if self.s.is_current(source) {
            self.s.object(source.slot).enchanted_player()
        } else {
            self.s.last_known(source)?.enchanted_player()
        }
    }

    /// The players the ability's source dealt combat damage to this turn. See CR 608.2h: the
    /// source is read where it is, and once it has left the battlefield, from the row kept as it
    /// left (`look_back::keep_damaging_sources`). One with no row had damaged nobody.
    #[cold]
    #[inline(never)]
    fn damaged_by_source(&self) -> PlayerSet {
        let Some(source) = self.subject.of.source else {
            return PlayerSet::NOBODY;
        };
        self.s.combat_damaged_by(source)
    }

    /// Whether the ability's source dealt any of `players` combat damage this turn
    /// ([`vellum_card::Condition::DealtCombatDamageByThis`]). A player who has left the game since
    /// still was dealt it (see CR 800.4i).
    #[cold]
    #[inline(never)]
    pub(super) fn dealt_combat_damage_to(&self, players: Players) -> bool {
        let dealt = self.damaged_by_source();
        let named = self.players(players);
        (self.s.with_departed_actors(players, named).in_seat_order())
            .any(|player| dealt.contains(player))
    }

    /// The players the ability's source attacked this turn, read as [`Self::damaged_by_source`]
    /// reads those it damaged. What the card becomes after it left is another object, which
    /// attacked nobody (see CR 400.7).
    #[cold]
    #[inline(never)]
    fn attacked_by_source(&self) -> PlayerSet {
        let Some(source) = self.subject.of.source else {
            return PlayerSet::NOBODY;
        };
        if self.s.is_current(source) {
            return self.s.players_attacked(source.slot);
        }
        (self.s.last_known(source))
            .map_or(PlayerSet::NOBODY, crate::state::LastKnown::players_attacked)
    }

    /// "That player": the player an instruction is being done for, or the player the
    /// ability's event was about.
    pub(crate) fn that_player(&self) -> Seat {
        (self.registers.that_player).unwrap_or_else(|| self.event_player())
    }

    /// The player the ability's event was about.
    pub(super) fn event_player(&self) -> Seat {
        if self.subject.info.carries_group() {
            self.player_of_group()
        } else {
            self.subject.info.player()
        }
    }

    /// "That player" of an ability that carries a group of objects, whose handle takes the place
    /// of the event's player: the attacking player of a trigger on a declaration of attackers,
    /// which resolves in the same turn (see [CR 508.1a]): "The active player chooses which
    /// creatures that they control, if any, will attack." An ability that carries the planeswalker
    /// a creature attacks keeps the defending player as its amount
    /// ([`State::carry_attacked`](crate::state::State::carry_attacked)). One that names the source of
    /// damage dealt to a permanent is about that permanent's controller. No other event of such an
    /// ability involves a player.
    ///
    /// [CR 508.1a]: https://yawgatog.com/resources/magic-rules/#R5081a
    #[cold]
    #[inline(never)]
    fn player_of_group(&self) -> Seat {
        let ability = crate::stack::trigger::ability(self.t, &self.subject.of);
        if ability.names_attacked() {
            return Seat::ALL[self.subject.info.amount.to_usize()];
        }
        if ability.names_triggered_dealer() {
            return (self
                .controllers(Objects::TriggeredOn)
                .in_seat_order()
                .next())
            .unwrap_or_else(|| self.subject.info.player());
        }
        // The controller of the sources of damage dealt to the players an ability carries.
        if ability
            .trigger()
            .is_some_and(vellum_card::Trigger::names_damaged_players)
        {
            return (self.s.carried_linked_player(self.subject.info)).unwrap_or_else(|| self.you());
        }
        // The player who put the counters that an ability carries.
        if ability
            .trigger()
            .is_some_and(vellum_card::Trigger::is_on_putters_own)
        {
            return (self.s.carried_linked_player(self.subject.info)).unwrap_or_else(|| self.you());
        }
        // The player that the creatures an ability carries attack (see CR 508.5a).
        if ability
            .trigger()
            .is_some_and(vellum_card::Trigger::is_about_the_attacked_player)
        {
            return (self.s.carried_linked_player(self.subject.info))
                .unwrap_or_else(|| self.s.turn().active());
        }
        // So is the player whose step made a delayed ability trigger that carries several cards.
        let active = ability.trigger().is_some_and(|trigger| {
            matches!(trigger.event, vellum_card::TriggerEvent::PlayerAttacks(_))
                || trigger.until == Some(vellum_card::Duration::WhileAnyCarriedExiled)
        });
        if active {
            self.s.turn().active()
        } else {
            self.subject.info.player()
        }
    }

    /// The players an [`Amount::PlayersWho`] asks its condition of. Those who have left are asked
    /// only for what they did (see CR 800.4i), and a graveyard that every player shares is one
    /// graveyard: "each graveyard with seven or more cards in it".
    pub(super) fn counted_players(&self, players: Players, amount: &Amount) -> PlayerSet {
        let named = self.players(players);
        let Amount::PlayersWho(_, condition) = amount else {
            return named;
        };
        if matches!(condition, Condition::Compare(Amount::Tally(..), ..)) {
            return self.s.with_departed_actors(players, named);
        }
        if players == Players::EachPlayer && graveyards_with(amount).is_some() {
            let owners = self.s.zone_owners(Zone::Graveyard);
            return named.filter(|player| owners.contains(player));
        }
        named
    }

    /// Every one of `players` whose life total is the one that `extreme` picks among all of them:
    /// the greatest or the least.
    pub(in crate::interpret) fn with_life(
        &self,
        players: PlayerSet,
        extreme: fn(i64, i64) -> i64,
    ) -> PlayerSet {
        let life = |player| self.s.player(player).life().to_i64();
        let Some(picked) = players.in_seat_order().map(life).reduce(extreme) else {
            return PlayerSet::NOBODY;
        };
        let mut who = PlayerSet::NOBODY;
        for player in players
            .in_seat_order()
            .filter(|&player| life(player) == picked)
        {
            who.insert(player);
        }
        who
    }

    /// The permanents these players control, or the cards in their own zones.
    ///
    /// See [CR 110.2]: "Every permanent has a controller." The controller can differ
    /// from the owner, so battlefield membership is read by controller.
    ///
    /// [CR 110.2]: https://yawgatog.com/resources/magic-rules/#R1102
    #[inline]
    pub(super) fn zone_of(&self, players: Players, zone: Zone) -> Bitboard<L::Slot> {
        let players = self.players(players);
        if zone == Zone::Battlefield {
            return self
                .s
                .permanents_with_derived()
                .filter_map(|(slot, derived)| players.contains(derived.controller).then_some(slot))
                .collect();
        }
        let mut within = Bitboard::EMPTY;
        for player in players.in_seat_order() {
            within |= self.s.zone(ZoneKey::Of(player, zone));
        }
        self.s.only_cards(within)
    }
}
