//! Constructors of the triggers on turn steps and the other events that need no module of their
//! own.

use super::{CastNumber, PlayKind, Subject, Trigger, TriggerEvent};
use crate::continuous::{Draws, Duration};
use crate::counter::CounterKind;
use crate::effect::{Condition, Players};
use crate::filter::Filter;
use crate::ids::{TurnStep, Zone, ZoneSet};

impl Trigger {
    /// "At the beginning of [whose] [step]."
    pub const fn step(step: TurnStep, whose: Players) -> Trigger {
        Trigger::of(TriggerEvent::Step(step), Subject::A(Filter::Any)).whose(whose)
    }

    /// "At the beginning of [whose] first [step] each turn." A skipped step never begins
    /// and does not trigger the ability (see [CR 614.10a]).
    ///
    /// [CR 614.10a]: https://yawgatog.com/resources/magic-rules/#R61410a
    pub const fn first_step(step: TurnStep, whose: Players) -> Trigger {
        Trigger::of(TriggerEvent::FirstStep(step), Subject::A(Filter::Any)).whose(whose)
    }

    /// "Whenever [subject] becomes the target of a backup ability"
    /// ([`TriggerEvent::BecomesTargetOfBackupAbility`], [`crate::Ability::as_backup`]). As with
    /// [`TriggerEvent::BecomesTargetOfSpellOrAbility`], an effect names the ability that targeted
    /// as [`crate::Objects::TriggeredOn`] ("that ability"), and the player is its controller.
    /// Mirror-Shield Hoplite.
    pub const fn becomes_target_of_backup(subject: Subject) -> Trigger {
        Trigger::of(TriggerEvent::BecomesTargetOfBackupAbility, subject)
    }

    /// "Whenever [subject] becomes the target of a [filter] spell"
    /// ([`TriggerEvent::BecomesTargetOfSpellOf`]). An effect names the spell as
    /// [`crate::Objects::TriggeredOn`], and the player is its controller. Brine Comber's "an Aura
    /// spell".
    pub const fn becomes_target_of_spell(subject: Subject, filter: &'static Filter) -> Trigger {
        Trigger::of(TriggerEvent::BecomesTargetOfSpellOf(filter), subject)
    }

    /// "Whenever [subject] becomes the target of a [filter] spell, [subject] ..."
    /// ([`TriggerEvent::BecomesTargetOfSpellPermanentOf`]). An effect names the permanent
    /// targeted ("that creature") as [`crate::Objects::TriggeredOn`], and the player is the
    /// spell's controller. Wild Defiance's "an instant or sorcery spell".
    pub const fn permanent_becomes_target_of_spell(
        subject: Subject,
        filter: &'static Filter,
    ) -> Trigger {
        Trigger::of(
            TriggerEvent::BecomesTargetOfSpellPermanentOf(filter),
            subject,
        )
    }

    /// "Whenever [subject] becomes the target of an ability of a [source]"
    /// ([`TriggerEvent::BecomesTargetOfAbilityOf`]). `source` is asked of the object whose
    /// ability targeted, while it is still where the ability came from.
    pub const fn becomes_target_of_ability_from(
        subject: Subject,
        source: &'static Filter,
    ) -> Trigger {
        Trigger::of(TriggerEvent::BecomesTargetOfAbilityOf(source), subject)
    }

    /// "Whenever [subject] becomes the target of an ability that targets only it"
    /// ([`TriggerEvent::AbilityTargetingOnly`]), whoever controls the ability. "That ability" is
    /// [`crate::Objects::TriggeredOn`]. Agrus Kos, Eternal Soldier.
    pub const fn becomes_only_target_of_ability(subject: Subject) -> Trigger {
        Trigger::of(TriggerEvent::AbilityTargetingOnly, subject)
    }

    /// "At the beginning of [whose] main phase."
    pub const fn main_phase(whose: Players) -> Trigger {
        Trigger::of(TriggerEvent::MainPhase, Subject::A(Filter::Any)).whose(whose)
    }

    /// "Whenever [whose] become the monarch", "whenever [whose] take the initiative".
    pub const fn takes(designation: crate::PlayerDesignation, whose: Players) -> Trigger {
        Trigger::of(TriggerEvent::Takes(designation), Subject::A(Filter::Any)).whose(whose)
    }

    /// "Whenever one or more" objects match an enters, dies, leaves or sacrifice event, or fight or
    /// become blocked, or
    /// arrive in or leave a graveyard, or are put into exile, or players are dealt damage
    /// ([`Trigger::player_dealt`]) or discard ([`Trigger::discards`], once for each player who
    /// does): once for all that one event moves
    /// ([CR 603.2c]): "An ability triggers only once each time its trigger event occurs." Permanents that enter together are one such
    /// event ([CR 603.6a]): "Each time an event puts one or more permanents onto the
    /// battlefield, all permanents on the battlefield (including the newcomers) are checked".
    /// A batched enters trigger says whose permanents in its subject's filter. Its effect names
    /// all of them with [`crate::Objects::Carried`].
    ///
    /// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
    /// [CR 603.6a]: https://yawgatog.com/resources/magic-rules/#R6036a
    #[must_use]
    pub const fn batched(self) -> Trigger {
        Trigger {
            batched: true,
            ..self
        }
    }

    /// Whether it is about one permanent that leaves the battlefield, is sacrificed or dies, each
    /// matched as the permanent leaves (see CR 603.10a).
    pub const fn is_departure(&self) -> bool {
        !self.batched
            && matches!(
                self.event,
                TriggerEvent::Dies
                    | TriggerEvent::DiesOrExiled
                    | TriggerEvent::DiesOrPutIntoCommandZone
                    | TriggerEvent::Leaves
                    | TriggerEvent::LeavesWithoutDying
                    | TriggerEvent::ReturnedToHand
                    | TriggerEvent::Sacrifices
                    | TriggerEvent::SacrificedWhileCasting(_)
            )
    }

    /// Whether this is "whenever one or more ... enter": one event for all the permanents that
    /// enter together ([`Trigger::batched`]).
    pub const fn is_batched_entry(&self) -> bool {
        self.batched
            && matches!(
                self.event,
                TriggerEvent::Enters
                    | TriggerEvent::EntersFromOrCastFrom(_)
                    | TriggerEvent::EntersUnplayed
                    | TriggerEvent::EntersFromOutsideHand
            )
    }

    /// Whether this or an event joined to it asks where a permanent's spell was cast from
    /// ([`TriggerEvent::EntersFromOrCastFrom`]), which the permanent then has to remember.
    pub fn reads_cast_zone(&self) -> bool {
        self.events()
            .any(|event| matches!(event.event, TriggerEvent::EntersFromOrCastFrom(_)))
    }

    /// "Whenever one or more [creatures] deal combat damage to [whose]", once for each player
    /// dealt damage and each controller of such creatures. "That player"
    /// ([`Players::ThatPlayer`]) is the player dealt damage, except that with
    /// [`Players::You`], where that is you, it is the creatures' controller.
    pub const fn combat_damage_batch(creatures: Filter, whose: Players) -> Trigger {
        Trigger::of(TriggerEvent::CombatDamageBatch, Subject::A(creatures)).whose(whose)
    }

    /// "Whenever one or more [creatures] deal combat damage to [whose] or battle", once for each
    /// player and each battle dealt damage and each controller of such creatures
    /// ([`TriggerEvent::CombatDamageBatchOrBattle`]). The effect names the creatures that dealt
    /// the damage as [`crate::Objects::Carried`] ("one of those Dragons").
    pub const fn combat_damage_batch_or_battle(creatures: Filter, whose: Players) -> Trigger {
        Trigger::of(
            TriggerEvent::CombatDamageBatchOrBattle,
            Subject::A(creatures),
        )
        .whose(whose)
    }

    /// "Whenever the Ring tempts [whose]" ([`TriggerEvent::RingTempts`]), as on Faramir, Field
    /// Commander, whose "if you chose a creature other than Faramir as your Ring-bearer" is
    /// [`crate::Condition::ChoseOtherRingBearer`].
    pub const fn ring_tempts(whose: Players) -> Trigger {
        Trigger::of(TriggerEvent::RingTempts, Subject::A(Filter::Any)).whose(whose)
    }

    /// "Whenever [whose] choose a creature as your Ring-bearer"
    /// ([`TriggerEvent::ChoosesRingBearer`]), as on Call of the Ring.
    pub const fn chooses_ring_bearer(whose: Players) -> Trigger {
        Trigger::of(TriggerEvent::ChoosesRingBearer, Subject::A(Filter::Any)).whose(whose)
    }

    /// "Whenever [whose] gain life" ([`TriggerEvent::GainsLife`]), as on Heliod, Sun-Crowned
    /// and Ajani's Pridemate.
    pub const fn gains_life(whose: Players) -> Trigger {
        Trigger::of(TriggerEvent::GainsLife, Subject::A(Filter::Any)).whose(whose)
    }

    /// "Whenever a [filter] spell causes [whose] to gain life"
    /// ([`TriggerEvent::GainsLifeFromSpell`]), whoever controls the spell. The spell causes what
    /// its instructions do: the life they have the player gain, and the lifelink of the damage
    /// they have the spell or any other source deal. Each is a life gain event of its own, so a
    /// spell with both triggers it twice. Life gained from an ability, even one of such a
    /// spell's card, is caused by no spell. As on Firesong and Sunspeaker.
    pub const fn gains_life_from_spell(whose: Players, filter: &'static Filter) -> Trigger {
        Trigger::of(
            TriggerEvent::GainsLifeFromSpell(filter),
            Subject::A(Filter::Any),
        )
        .whose(whose)
    }

    /// "Whenever [whose] get one or more [kind] counters" ([`TriggerEvent::GetsCounters`]),
    /// as on Aether Revolt.
    pub const fn gets_counters(whose: Players, kind: CounterKind) -> Trigger {
        Trigger::of(TriggerEvent::GetsCounters(kind), Subject::A(Filter::Any)).whose(whose)
    }

    /// "Whenever [whose] loses life" ([`TriggerEvent::LosesLife`]): once for each life loss event.
    /// Life lost to an effect ([CR 119.3]), to damage ([CR 119.2]): "Damage dealt to a player
    /// normally causes that player to lose that much life.", and to paying life ([CR 119.4]):
    /// "If a player pays life, the payment is subtracted from their life total; in other words,
    /// the player loses that much life." all count. A source's noncombat damage to a player is
    /// one event, and all the combat damage a player is dealt in one step is one, since it is
    /// dealt at once ([CR 510.2]): "all combat damage that's been assigned is dealt
    /// simultaneously." Losing 0 life is no event. No subject. The player is the one who lost
    /// life ("that player"), and the amount how much ("that much", [`crate::Amount::Carried`]).
    /// Exquisite Blood's and Bloodthirsty Conqueror's "Whenever an opponent loses life".
    ///
    /// [CR 119.2]: https://yawgatog.com/resources/magic-rules/#R1192
    /// [CR 119.3]: https://yawgatog.com/resources/magic-rules/#R1193
    /// [CR 119.4]: https://yawgatog.com/resources/magic-rules/#R1194
    /// [CR 510.2]: https://yawgatog.com/resources/magic-rules/#R5102
    pub const fn loses_life(whose: Players) -> Trigger {
        Trigger::of(TriggerEvent::LosesLife, Subject::A(Filter::Any)).whose(whose)
    }

    /// "Whenever one or more [whose] each lose exactly N life"
    /// ([`TriggerEvent::LosesExactLife`]): once for each event in which any of the players
    /// lost exactly this much life in all, however many of them did ([CR 603.2c]): "An ability
    /// triggers only once each time its trigger event occurs." What a player loses to several
    /// sources that deal damage at the same time is one total ([CR 510.2]): "all combat damage
    /// that's been assigned is dealt simultaneously." A player who loses another amount in the
    /// same event neither triggers it nor stops it. N is 1 or more, since losing 0
    /// life is no event. No subject, and the trigger names no player, because it is about all of
    /// them together. Ob Nixilis, Captive Kingpin's.
    ///
    /// [CR 510.2]: https://yawgatog.com/resources/magic-rules/#R5102
    /// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
    pub const fn opponents_lose_exact_life(n: u8) -> Trigger {
        assert!(n > 0, "losing 0 life is no event");
        Trigger::of(TriggerEvent::LosesExactLife(n), Subject::A(Filter::Any))
            .whose(Players::EachOpponent)
    }

    /// "Whenever [subject] enters attacking" ([`TriggerEvent::EntersAttacking`]). Beside
    /// [`Trigger::of`] [`TriggerEvent::Attacks`] with the same subject and effect, and
    /// [`crate::Ability::in_paragraph_before`], it is "attacks or enters attacking", as on Arni
    /// Metalbrow.
    pub const fn enters_attacking(subject: Subject) -> Trigger {
        Trigger::of(TriggerEvent::EntersAttacking, subject)
    }

    /// "When [whose] loses the game" ([`TriggerEvent::PlayerLoses`]).
    pub const fn player_loses(whose: Players) -> Trigger {
        Trigger::of(TriggerEvent::PlayerLoses, Subject::A(Filter::Any)).whose(whose)
    }

    /// "Whenever [whose] create one or more tokens" that `tokens` accepts.
    pub const fn creates_tokens(whose: Players, tokens: Filter) -> Trigger {
        Trigger::of(TriggerEvent::CreatesTokens, Subject::A(tokens)).whose(whose)
    }

    /// "Whenever [whose] create a token" that `tokens` accepts: once per token created
    /// ([CR 603.2c](https://yawgatog.com/resources/magic-rules/#R6032c)).
    pub const fn creates_token(whose: Players, tokens: Filter) -> Trigger {
        Trigger::of(TriggerEvent::CreatesTokenEach, Subject::A(tokens)).whose(whose)
    }

    /// "Whenever the final chapter ability of a Saga [whose] control triggers", whether or not
    /// it then resolves ([CR 715.2d](https://yawgatog.com/resources/magic-rules/#R7152d)): "A
    /// Saga's final chapter number is the greatest value among chapter abilities it has."
    pub const fn final_saga_chapter_triggers(whose: Players) -> Trigger {
        Trigger::of(
            TriggerEvent::AbilityTriggers {
                cause: crate::Cause::FinalChapter,
            },
            Subject::A(Filter::Any),
        )
        .whose(whose)
    }

    /// "Whenever the final chapter ability of a Saga [whose] control resolves"
    /// ([CR 715.2d](https://yawgatog.com/resources/magic-rules/#R7152d)).
    pub const fn final_saga_chapter_resolves(whose: Players) -> Trigger {
        Trigger::of(
            TriggerEvent::FinalSagaChapterResolves,
            Subject::A(Filter::Any),
        )
        .whose(whose)
    }

    /// "Whenever [whose] cast a spell" that `spell` accepts.
    pub const fn casts(whose: Players, spell: Filter) -> Trigger {
        Trigger::of(TriggerEvent::Casts, Subject::A(spell)).whose(whose)
    }

    /// "Whenever [whose] cast a spell" that `spell` accepts, from `zone`.
    pub const fn casts_from(whose: Players, spell: Filter, zone: Zone) -> Trigger {
        Trigger::of(TriggerEvent::CastsFrom(zone), Subject::A(spell)).whose(whose)
    }

    /// "Whenever [whose] cast a spell using teamwork" that `spell` accepts.
    pub const fn casts_using_teamwork(whose: Players, spell: Filter) -> Trigger {
        Trigger::of(TriggerEvent::CastUsingTeamwork, Subject::A(spell)).whose(whose)
    }

    /// "Whenever [whose] play a land or cast a spell from [zones]"
    /// ([`TriggerEvent::PlaysFrom`]): Ghost-Spider, Shadow of the Goblin.
    pub const fn plays_from(whose: Players, from: ZoneSet) -> Trigger {
        Trigger::of(
            TriggerEvent::PlaysFrom {
                from,
                kind: PlayKind::LandOrSpell,
            },
            Subject::A(Filter::Any),
        )
        .whose(whose)
    }

    /// "Whenever [whose] play a card" that `card` accepts from `from`.
    pub const fn plays_card(whose: Players, from: ZoneSet, card: Filter) -> Trigger {
        Trigger::of(
            TriggerEvent::PlaysFrom {
                from,
                kind: PlayKind::Card,
            },
            Subject::A(card),
        )
        .whose(whose)
    }

    /// "When [whose] cast [card] this way", "When they do": [whose] play a card that `card` accepts
    /// under the permission that a static ability of the same permanent gives, linked to this one
    /// ([CR 603.11]): "These objects combine the abilities into one paragraph, with the static
    /// ability first, followed by each triggered ability that’s linked to it." A card
    /// played under any other permission triggers nothing, and neither does one if the permanent has
    /// left by the time the spell becomes cast. The permissions that say which permanent gave them are those to cast from the top of a library and
    /// [`crate::Governed::LinkedPlayOnOwnTurn`]. Galea, Kindler of Hope.
    ///
    /// [CR 603.11]: https://yawgatog.com/resources/magic-rules/#R60311
    pub const fn plays_this_way(whose: Players, card: Filter) -> Trigger {
        Trigger::of(TriggerEvent::PlaysThisWay, Subject::A(card)).whose(whose)
    }

    /// "Until end of turn, whenever you play a land or cast a spell this way": the player plays
    /// one of the cards in exile that this delayed ability carries ([`crate::Effect::Delay`] with
    /// the cards an instruction before exiled). The object it triggers on is the land or the
    /// spell the card became ([CR 400.7h], [CR 400.7i]): "If an effect allows a land card to be
    /// played, other parts of that effect can find the new object that land card becomes after it
    /// moves to the battlefield as a result of being played this way." It triggers once for each
    /// card. Apple of Eden, Isu Relic.
    ///
    /// [CR 400.7h]: https://yawgatog.com/resources/magic-rules/#R4007h
    /// [CR 400.7i]: https://yawgatog.com/resources/magic-rules/#R4007i
    pub const PLAYS_THIS_WAY: Trigger = Trigger::of(
        TriggerEvent::PlaysFrom {
            from: ZoneSet::of(Zone::Exile),
            kind: PlayKind::LandOrSpell,
        },
        Subject::Carried(Filter::Any),
    )
    .whose(Players::You)
    .until(Duration::EndOfTurn);

    /// "When you cast a spell this way": [`Trigger::PLAYS_THIS_WAY`] of spells alone, so a land
    /// played under the permission triggers nothing, as no land is cast ([CR 305.9]). The Ruinous
    /// Powers.
    ///
    /// [CR 305.9]: https://yawgatog.com/resources/magic-rules/#R3059
    pub const CASTS_THIS_WAY: Trigger = Trigger {
        subject: Subject::Carried(Filter::Not(&Filter::Types(crate::Types::LAND))),
        ..Trigger::PLAYS_THIS_WAY
    };

    /// "When you play a card this way", of the one card in exile that this delayed ability
    /// carries: [`Trigger::PLAYS_THIS_WAY`], but it triggers once ([CR 603.7b]), and it ends with
    /// the turn, as the permission to play the card does. Fires of Mount Doom.
    ///
    /// [CR 603.7b]: https://yawgatog.com/resources/magic-rules/#R6037b
    pub const PLAYS_A_CARD_THIS_WAY: Trigger = Trigger {
        event: TriggerEvent::PlaysFrom {
            from: ZoneSet::of(Zone::Exile),
            kind: PlayKind::Card,
        },
        until: None,
        ..Trigger::PLAYS_THIS_WAY.next_this_turn()
    };

    /// "When you cast it this turn", of the one card in a graveyard that this delayed ability
    /// carries. The object it triggers on is the spell the card became ([CR 400.7h]). A creature
    /// card that is a land and is played as one is not cast, so it triggers nothing. Havengul Lich.
    ///
    /// [CR 400.7h]: https://yawgatog.com/resources/magic-rules/#R4007h
    pub const CASTS_IT_THIS_TURN: Trigger = Trigger::of(
        TriggerEvent::PlaysFrom {
            from: ZoneSet::of(Zone::Graveyard),
            kind: PlayKind::LandOrSpell,
        },
        Subject::Carried(Filter::Not(&Filter::Types(crate::Types::LAND))),
    )
    .whose(Players::You)
    .next_this_turn();

    /// "Whenever [whose] cast a spell" that `spell` accepts, "from anywhere other than your
    /// hand" ([`TriggerEvent::PlaysFrom`]): Spider-Verse.
    pub const fn casts_outside_hand(whose: Players, spell: Filter) -> Trigger {
        Trigger::of(
            TriggerEvent::PlaysFrom {
                from: ZoneSet::OUTSIDE_HAND,
                kind: PlayKind::Spell,
            },
            Subject::A(spell),
        )
        .whose(whose)
    }

    /// This cast trigger only matches the specified spell number in the turn.
    #[must_use]
    pub const fn numbered(self, cast_number: CastNumber) -> Trigger {
        Trigger {
            cast_number: Some(cast_number),
            ..self
        }
    }

    /// "When this card is put into [whose] graveyard from `from`", or "from anywhere" when
    /// `from` is `None` ([`TriggerEvent::PutIntoGraveyard`]).
    pub const fn put_into_graveyard(whose: Players, from: Option<Zone>) -> Trigger {
        Trigger::of(TriggerEvent::PutIntoGraveyard { from }, Subject::This).whose(whose)
    }

    /// "Whenever [subject] is put into a graveyard from [zones]."
    pub const fn put_into_graveyard_from(from: ZoneSet, subject: Subject) -> Trigger {
        Trigger::of(TriggerEvent::PutIntoGraveyardFrom(from), subject)
    }

    /// "Whenever a card that `card` accepts leaves [whose] graveyard"
    /// ([`TriggerEvent::LeavesGraveyard`]).
    pub const fn leaves_graveyard(whose: Players, card: Filter) -> Trigger {
        Trigger::of(TriggerEvent::LeavesGraveyard, Subject::A(card)).whose(whose)
    }

    /// "When this card is put into your hand from your graveyard", of an ability that works in the
    /// graveyard ([`TriggerEvent::ReturnedFromGraveyardToHand`]).
    pub const RETURNED_FROM_GRAVEYARD_TO_HAND: Trigger =
        Trigger::of(TriggerEvent::ReturnedFromGraveyardToHand, Subject::This).whose(Players::You);

    /// "Whenever one or more cards that `card` accepts are put into exile from `from`"
    /// ([`TriggerEvent::PutIntoExile`]), whoever owns the zones. With [`Trigger::whose`], "from
    /// your library and/or your graveyard".
    pub const fn put_into_exile(from: ZoneSet, card: Filter) -> Trigger {
        Trigger::of(TriggerEvent::PutIntoExile { from }, Subject::A(card)).batched()
    }

    /// "Whenever one or more cards that `card` accepts are put into exile", from any zone and
    /// whoever owns them ([`TriggerEvent::PutIntoExile`]): a card from a hand and a spell
    /// represented by a card count too. Stonebinder's Familiar.
    pub const fn put_into_exile_from_anywhere(card: Filter) -> Trigger {
        Trigger::put_into_exile(ZoneSet::NOT_EXILE, card)
    }

    /// "Whenever one or more [permanents] and/or [cards in a graveyard] are put into exile", what
    /// `object` accepts put there from `from`, tokens included
    /// ([`TriggerEvent::PermanentOrCardPutIntoExile`]).
    pub const fn permanent_or_card_put_into_exile(from: ZoneSet, object: Filter) -> Trigger {
        Trigger::of(
            TriggerEvent::PermanentOrCardPutIntoExile { from },
            Subject::A(object),
        )
        .batched()
    }

    /// "Whenever [a permanent] is exiled from the battlefield"
    /// ([`TriggerEvent::PermanentOrCardPutIntoExile`]): once for each permanent of `subject` that is
    /// exiled, however many are exiled together, tokens included. `subject` is [`Subject::A`] or
    /// [`Subject::Another`]. Soulherder.
    pub const fn exiled_from_battlefield(subject: Subject) -> Trigger {
        Trigger::of(
            TriggerEvent::PermanentOrCardPutIntoExile {
                from: ZoneSet::BATTLEFIELD,
            },
            subject,
        )
    }

    /// "Whenever one or more [subject] phase out" ([`TriggerEvent::PhasesOut`]), once for all that
    /// phase out together. What phases out because it is attached to a permanent that does counts
    /// ([CR 702.26g]): "any Auras, Equipment, or Fortifications attached to that permanent phase out
    /// at the same time." An ability of one of the permanents phasing out triggers too
    /// ([CR 603.10b]): "Abilities that trigger when a permanent phases out look back in time."
    /// `subject` is [`Subject::A`] or [`Subject::Another`]. The War Doctor.
    ///
    /// [CR 603.10b]: https://yawgatog.com/resources/magic-rules/#R60310b
    /// [CR 702.26g]: https://yawgatog.com/resources/magic-rules/#R70226g
    pub const fn one_or_more_phase_out(subject: Subject) -> Trigger {
        Trigger::of(TriggerEvent::PhasesOut, subject).batched()
    }

    /// "When this creature phases out", directly or with what it is attached to, because of its
    /// own phasing or of an effect. It looks back in time ([CR 603.10b]): "Abilities that trigger
    /// when a permanent phases out look back in time." Phasing out is no leaving the battlefield
    /// (CR 702.26d), so "phases out or leaves the battlefield" joins [`Trigger::LEAVES`] to it
    /// with [`Trigger::also`]. Ertai's Familiar.
    ///
    /// [CR 603.10b]: https://yawgatog.com/resources/magic-rules/#R60310b
    pub const PHASES_OUT: Trigger = Trigger::of(TriggerEvent::PhasesOut, Subject::This);

    /// "Whenever this creature phases in" ([`TriggerEvent::PhasesIn`]).
    pub const PHASES_IN: Trigger = Trigger::of(TriggerEvent::PhasesIn, Subject::This);

    /// "When this is exiled from the battlefield while you're activating a craft ability"
    /// ([`TriggerEvent::ExiledToCraft`]).
    pub const EXILED_TO_CRAFT: Trigger = Trigger::of(TriggerEvent::ExiledToCraft, Subject::This);

    /// Whether this is a "one or more cards leave a graveyard" trigger.
    pub const fn is_batched_graveyard_departure(&self) -> bool {
        self.batched && matches!(self.event, TriggerEvent::LeavesGraveyard)
    }

    /// Whether this is "whenever one or more ... are put into exile"
    /// ([`TriggerEvent::PutIntoExile`], [`TriggerEvent::PermanentOrCardPutIntoExile`]) or "causes one
    /// or more cards to be exiled from [a library]" ([`TriggerEvent::ExiledFromLibrary`]), or
    /// "are put into exile from your hand or ..." ([`TriggerEvent::ExiledFromHandOrByYou`]).
    pub const fn is_batched_exile(&self) -> bool {
        self.batched
            && matches!(
                self.event,
                TriggerEvent::PutIntoExile { .. }
                    | TriggerEvent::PermanentOrCardPutIntoExile { .. }
                    | TriggerEvent::ExiledFromLibrary { .. }
                    | TriggerEvent::ExiledFromHandOrByYou
            )
    }

    /// Whether this is "whenever one or more ... die" ([`TriggerEvent::Dies`]).
    pub const fn is_batched_dies(&self) -> bool {
        self.batched && matches!(self.event, TriggerEvent::Dies)
    }

    /// "Whenever [whose] discard a card."
    pub const fn discards(whose: Players) -> Trigger {
        Trigger::of(TriggerEvent::Discards, Subject::A(Filter::Any)).whose(whose)
    }

    /// "When you discard this card": the discarder is its owner, who had it in hand. The ability
    /// works in the graveyard and in exile ([`crate::ZoneSet`]), where a discarded card with
    /// madness goes. Edgar's Awakening.
    pub const DISCARDED: Trigger =
        Trigger::of(TriggerEvent::Discards, Subject::This).whose(Players::You);

    /// "When a spell or ability an opponent controls causes you to discard this card"
    /// ([`TriggerEvent::DiscardedByOpponent`]): an opponent of the discarder controls the spell or
    /// ability that is resolving, whoever chose the card. The cost of casting a spell or activating
    /// an ability and the cleanup step's discard have no such cause. The ability works where
    /// [`Trigger::DISCARDED`]'s does. Orvar, the All-Form.
    pub const DISCARDED_BY_OPPONENT: Trigger =
        Trigger::of(TriggerEvent::DiscardedByOpponent, Subject::This).whose(Players::You);

    /// Excludes the first card the player actually draws in each of their own draw steps.
    /// This modifier applies to a trigger built with [`Trigger::draws`].
    #[must_use]
    pub const fn except_first_in_draw_step(self) -> Trigger {
        assert!(matches!(self.event, TriggerEvent::Draws(_)));
        Trigger {
            event: TriggerEvent::Draws(Draws::ExceptFirstInDrawStep),
            ..self
        }
    }

    /// Only the first card the player draws in each of their own draw steps: "Whenever you draw
    /// your first card during each of your draw steps". This modifier applies to a trigger built
    /// with [`Trigger::draws`].
    #[must_use]
    pub const fn first_in_draw_step(self) -> Trigger {
        assert!(matches!(self.event, TriggerEvent::Draws(_)));
        Trigger {
            event: TriggerEvent::Draws(Draws::FirstInDrawStep),
            ..self
        }
    }

    /// "When an exiled card enters under [whose] control this way"
    /// ([`TriggerEvent::ReturnedByThis`]), a delayed trigger. The ability is made by
    /// [`crate::effect::build::delay_with`] of [`crate::Objects::Those`], the cards that the
    /// [`crate::Effect::ExileUntilThisLeaves`] before it exiled.
    ///
    /// One of those cards returns to the battlefield as the source leaves it ([CR 610.3]), under
    /// the control of one of these players. Only that return makes the ability trigger. With no
    /// duration it triggers once, on the card its controller chooses if several enter together
    /// (see CR 603.7b). Lagrella, the Magpie.
    ///
    /// [CR 610.3]: https://yawgatog.com/resources/magic-rules/#R6103
    pub const fn returned_by_this(whose: Players) -> Trigger {
        Trigger::of(TriggerEvent::ReturnedByThis, Subject::A(Filter::Any))
            .whose(whose)
            .next()
    }

    /// "Whenever [whose] draw [their] `n`th card each turn": once a turn, as the `n`th card
    /// is drawn.
    pub const fn draws_nth(whose: Players, n: u8) -> Trigger {
        assert!(n > 0, "the first card drawn is the first");
        Trigger::of(TriggerEvent::Draws(Draws::Nth(n)), Subject::A(Filter::Any)).whose(whose)
    }

    /// "Whenever [whose] draw [their] first or second card each turn", or any of their first
    /// `n`: once for each of those cards.
    pub const fn draws_first_to(whose: Players, n: u8) -> Trigger {
        assert!(n > 1, "the first card alone is `draws_nth`");
        Trigger::of(
            TriggerEvent::Draws(Draws::FirstTo(n)),
            Subject::A(Filter::Any),
        )
        .whose(whose)
    }

    /// "Whenever [whose] draw a card."
    pub const fn draws(whose: Players) -> Trigger {
        Trigger::of(TriggerEvent::Draws(Draws::Each), Subject::A(Filter::Any)).whose(whose)
    }

    /// "Whenever [whose] roll one or more dice."
    pub const fn rolled_dice(whose: Players) -> Trigger {
        Trigger::of(TriggerEvent::RolledDice, Subject::A(Filter::Any)).whose(whose)
    }

    /// "Whenever [whose] roll one or more dice, ... equal to the result": [`Trigger::rolled_dice`],
    /// with the total of the dice kept as [`crate::Amount::Carried`] ([`TriggerEvent::DiceKept`]).
    /// Vexing Puzzlebox.
    pub const fn dice_kept(whose: Players) -> Trigger {
        Trigger::of(TriggerEvent::DiceKept, Subject::A(Filter::Any)).whose(whose)
    }

    /// "Whenever [whose] win a coin flip", once for each flip won
    /// ([`TriggerEvent::WinsCoinFlip`]): Chance Encounter and Tavern Scoundrel.
    pub const fn wins_coin_flip(whose: Players) -> Trigger {
        Trigger::of(TriggerEvent::WinsCoinFlip, Subject::A(Filter::Any)).whose(whose)
    }

    /// "Whenever [whose] lose a coin flip", once for each flip lost
    /// ([`TriggerEvent::LosesCoinFlip`]): Karplusan Minotaur.
    pub const fn loses_coin_flip(whose: Players) -> Trigger {
        Trigger::of(TriggerEvent::LosesCoinFlip, Subject::A(Filter::Any)).whose(whose)
    }

    /// "When [whose] roll a natural [n]."
    pub const fn rolled_natural(whose: Players, n: u8) -> Trigger {
        Trigger::of(TriggerEvent::RolledNatural(n), Subject::A(Filter::Any)).whose(whose)
    }

    /// "Whenever [whose] roll a die's highest natural result", once for each die kept that shows its
    /// highest face ([`TriggerEvent::NaturalMaximum`]): Netherese Puzzle-Ward.
    pub const fn natural_maximum(whose: Players) -> Trigger {
        Trigger::of(TriggerEvent::NaturalMaximum, Subject::A(Filter::Any)).whose(whose)
    }

    /// "Whenever [whose] roll a [n] or higher", once for each die whose result is
    /// ([`TriggerEvent::RolledAtLeast`]): Mr. House, President and CEO.
    pub const fn rolled_at_least(whose: Players, n: u8) -> Trigger {
        Trigger::of(TriggerEvent::RolledAtLeast(n), Subject::A(Filter::Any)).whose(whose)
    }

    /// "Whenever [whose] roll a [n]", once for each die whose result is
    /// ([`TriggerEvent::RolledValue`]).
    pub const fn rolled_value(whose: Players, n: u8) -> Trigger {
        Trigger::of(TriggerEvent::RolledValue(n), Subject::A(Filter::Any)).whose(whose)
    }

    /// "Whenever [whose] roll a 1 or 2", once for each die whose result is from `min` to `max`
    /// ([`TriggerEvent::RolledDieInRange`]): Atomwheel Acrobats.
    pub const fn rolled_in_range(whose: Players, min: i64, max: i64) -> Trigger {
        Trigger::of(
            TriggerEvent::RolledDieInRange { min, max },
            Subject::A(Filter::Any),
        )
        .whose(whose)
    }

    /// "Whenever [whose] roll your third die each turn" ([`TriggerEvent::RolledNthDie`]): Resolute
    /// Veggiesaur.
    pub const fn rolled_nth_die(whose: Players, n: u8) -> Trigger {
        Trigger::of(TriggerEvent::RolledNthDie(n), Subject::A(Filter::Any)).whose(whose)
    }

    /// "Whenever [whose] roll a die", once for each die ([`TriggerEvent::RollsDie`]): The Space
    /// Family Goblinson.
    pub const fn rolls_die(whose: Players) -> Trigger {
        Trigger::of(TriggerEvent::RollsDie, Subject::A(Filter::Any)).whose(whose)
    }

    /// "Whenever this creature blocks a [filter] creature", once for each such attacker
    /// ([`TriggerEvent::Blocks`]), as on Skystinger.
    pub const fn blocks_a(what: &'static Filter) -> Trigger {
        Trigger::of(TriggerEvent::Blocks { what: Some(what) }, Subject::This)
    }

    /// "Whenever this creature becomes blocked by a [filter] creature", once for each such
    /// blocker ([`TriggerEvent::BecomesBlocked`]), as on Acolyte of the Inferno and Gloom Sower.
    pub const fn becomes_blocked_by(by: &'static Filter) -> Trigger {
        Trigger::of(TriggerEvent::BecomesBlocked { by: Some(by) }, Subject::This)
    }

    /// "Whenever [subject] becomes blocked by one or more [filter] creatures", once however many
    /// of its blockers the filter accepts ([CR 603.2c]): "An ability triggers only once each time
    /// its trigger event occurs." The creature that became blocked is the trigger's object, which
    /// effects name as [`crate::Objects::TriggeredOn`]. The subject is this creature or the one
    /// this is attached to. Hedron Blade.
    ///
    /// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
    pub const fn becomes_blocked_by_one_or_more(subject: Subject, by: &'static Filter) -> Trigger {
        Trigger::of(TriggerEvent::BecomesBlocked { by: Some(by) }, subject).batched()
    }

    /// "Whenever this creature blocks or becomes blocked by a [filter] creature", once for each
    /// such opposing creature ([`TriggerEvent::BlocksOrBecomesBlocked`]), as on Abomination
    /// and Ashmouth Hound.
    pub const fn blocks_or_becomes_blocked_by(by: &'static Filter) -> Trigger {
        Trigger::of(
            TriggerEvent::BlocksOrBecomesBlocked { by: Some(by) },
            Subject::This,
        )
    }

    /// "Whenever this creature blocks or becomes blocked by one or more matching creatures",
    /// once for them all ([CR 603.2c]). Amphibious Kavu.
    ///
    /// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
    pub const fn blocks_or_becomes_blocked_by_one_or_more_of(
        subject: Subject,
        by: &'static Filter,
    ) -> Trigger {
        Trigger::of(
            TriggerEvent::BlocksOrBecomesBlocked { by: Some(by) },
            subject,
        )
        .batched()
    }

    /// "Whenever [subject] blocks or becomes blocked by one or more creatures", once for them all
    /// ([`TriggerEvent::BlocksOrBecomesBlockedOnce`]), as on Godsend.
    pub const fn blocks_or_becomes_blocked_by_one_or_more(subject: Subject) -> Trigger {
        Trigger::of(TriggerEvent::BlocksOrBecomesBlockedOnce, subject)
    }

    /// "Whenever one or more [subject] block", once for each declaration of blockers
    /// ([CR 603.2c](https://yawgatog.com/resources/magic-rules/#R6032c)): "An ability triggers
    /// only once each time its trigger event occurs." It names no creature. Tide of War.
    pub const fn one_or_more_block(subject: Subject) -> Trigger {
        Trigger::of(TriggerEvent::Blocks { what: None }, subject).batched()
    }

    /// "When the last [kind] counter is removed from this" ([`TriggerEvent::LastCounterRemoved`]),
    /// as in Living End's suspend and Keldon Marauders's vanishing.
    pub const fn last_counter_removed(kind: CounterKind) -> Trigger {
        Trigger::of(TriggerEvent::LastCounterRemoved(kind), Subject::This)
    }

    /// "Whenever [subject] becomes tapped" ([`TriggerEvent::BecomesTapped`]), as on Magda,
    /// Brazen Outlaw and Fallowsage.
    pub const fn becomes_tapped(subject: Subject) -> Trigger {
        Trigger::of(TriggerEvent::BecomesTapped, subject)
    }

    /// "Whenever [subject] becomes tapped, if it isn't being declared as an attacker"
    /// ([`TriggerEvent::BecomesTappedNotAttacking`]), as on Verity Circle: every tap but the one
    /// that declaring a creature as an attacker makes ([CR 508.1f]): "The active player taps the
    /// chosen creatures. Tapping a creature when it's declared as an attacker isn't a cost;
    /// attacking simply causes creatures to become tapped." A creature that attacks already and is
    /// tapped by something else counts. The "if" is part of the event, because nothing later
    /// changes why the creature became tapped.
    ///
    /// [CR 508.1f]: https://yawgatog.com/resources/magic-rules/#R5081f
    pub const fn becomes_tapped_not_attacking(subject: Subject) -> Trigger {
        Trigger::of(TriggerEvent::BecomesTappedNotAttacking, subject)
    }

    /// "Whenever [whose] tap(s) an untapped [subject]" ([`TriggerEvent::Taps`]), as on Icewrought
    /// Sentry and Solitary Sanctuary. The subject leaves "untapped" out, because it is matched just
    /// after the permanent turned ([CR 701.26a]): "Only untapped permanents can be tapped."
    ///
    /// [CR 701.26a]: https://yawgatog.com/resources/magic-rules/#R70126a
    pub const fn taps(whose: Players, subject: Subject) -> Trigger {
        Trigger::of(TriggerEvent::Taps, subject).whose(whose)
    }

    /// "Whenever [subject] becomes untapped" ([`TriggerEvent::BecomesUntapped`]), as on Pain
    /// Seer and Hollowsage.
    pub const fn becomes_untapped(subject: Subject) -> Trigger {
        Trigger::of(TriggerEvent::BecomesUntapped, subject)
    }

    /// "Whenever you untap one or more [permanents] during your untap step"
    /// ([`TriggerEvent::UntapsInUntapStep`]), as on The Millennium Calendar.
    pub const fn you_untap_in_untap_step(permanents: Filter) -> Trigger {
        Trigger::of(TriggerEvent::UntapsInUntapStep, Subject::A(permanents))
            .whose(Players::You)
            .batched()
    }

    /// "Whenever one or more [permanents] die", for an effect that reads "the total power of
    /// those creatures" ([`TriggerEvent::DiesTotalingPower`]), as on The Skullspore Nexus.
    pub const fn dies_totaling_power(permanents: Filter) -> Trigger {
        Trigger::of(TriggerEvent::DiesTotalingPower, Subject::A(permanents)).batched()
    }

    /// "Whenever [gains] gains control of [subject] from [from]" (Zidane, Tantalus Thief's
    /// "Whenever an opponent gains control of a permanent from you"), or with any player
    /// gaining it, "when [from] lose control of [subject]" (Stolen Uniform's "When you lose
    /// control of that Equipment this turn"). It triggers once for each permanent
    /// ([CR 603.2c]): "An ability triggers only once each time its trigger event occurs.
    /// However, it can trigger repeatedly if one event contains multiple occurrences." The end
    /// of an effect that gave a player control is such a change. A permanent that leaves the
    /// battlefield is none, and the ability looks back in time ([CR 603.10d]): "Abilities that
    /// trigger when a player loses control of an object or when a player’s opponent gains
    /// control of an object from that player look back in time." So "you" is the player who
    /// controlled the source of the ability before the change.
    ///
    /// With [`Players::You`] as `gains` it is "when you gain control of [subject] from
    /// [from]", which does not look back: "you" is the player who gained control, and `from`
    /// is read for them. Risky Move's "from another player" is [`Players::EachOpponent`].
    ///
    /// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
    /// [CR 603.10d]: https://yawgatog.com/resources/magic-rules/#R60310d
    pub const fn control_changes(subject: Subject, gains: Players, from: Players) -> Trigger {
        Trigger::of(TriggerEvent::ControlChanges { from }, subject).whose(gains)
    }

    /// "Whenever [subject] becomes unattached from a permanent".
    pub const fn becomes_unattached(subject: Subject) -> Trigger {
        Trigger::of(TriggerEvent::BecomesUnattached, subject)
    }

    /// "Whenever [subject] becomes attached to [to]" ([`TriggerEvent::BecomesAttached`]), as
    /// Assimilation Aegis's "Whenever this Equipment becomes attached to a creature" says.
    pub const fn becomes_attached(subject: Subject, to: &'static Filter) -> Trigger {
        let event = TriggerEvent::BecomesAttached {
            to,
            no_greater_mana_value: false,
        };
        Trigger::of(event, subject)
    }

    /// "When this enters attached to [host]" ([`TriggerEvent::EntersAttached`]).
    pub const fn this_enters_attached(host: &'static Filter) -> Trigger {
        Trigger::of(TriggerEvent::EntersAttached(host), Subject::This)
    }

    /// "Whenever [subject] becomes attached to [to] with mana value less than or equal to that
    /// [subject]'s mana value" ([`TriggerEvent::BecomesAttached`]), as on Eriette, the Beguiler.
    pub const fn becomes_attached_to_no_greater(subject: Subject, to: &'static Filter) -> Trigger {
        let event = TriggerEvent::BecomesAttached {
            to,
            no_greater_mana_value: true,
        };
        Trigger::of(event, subject)
    }

    /// "When [condition]", a state trigger (CR 603.8).
    pub const fn state(condition: &'static Condition) -> Trigger {
        Trigger::of(TriggerEvent::State(condition), Subject::A(Filter::Any))
    }
}
