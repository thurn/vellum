//! Damage triggers. The source side: "whenever this creature deals combat damage to a
//! player", "whenever this creature deals combat damage to a creature". The recipient side:
//! "whenever this creature is dealt damage", "whenever you're dealt damage" and "whenever a
//! creature deals damage to you".

use super::{Subject, Trigger, TriggerEvent};
use crate::effect::build::creature;
use crate::effect::{Objects, Players};
use crate::filter::Filter;

/// Which damage a trigger counts, from the source or the recipient.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Dealing {
    /// Combat damage or not ("whenever this creature deals damage").
    Any,
    /// Combat damage only ("whenever this creature deals combat damage to a player").
    Combat,
    /// Noncombat damage only ("whenever a source you control deals noncombat damage to an
    /// opponent", Chandra's Incinerator's kin).
    Noncombat,
}

impl Dealing {
    const fn from_combat_only(combat: bool) -> Self {
        if combat { Self::Combat } else { Self::Any }
    }
}

/// Whom the damage is dealt to, for [`TriggerEvent::DealsDamage`]. It also says what the
/// trigger's object and player are.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DealtTo {
    /// Anything ("whenever this creature deals damage", Spiritmonger). The trigger's object is
    /// the source and its player the ability's controller.
    Anything,
    /// A player the trigger's `whose` accepts ("deals combat damage to a player", Hypnotic
    /// Specter). The trigger's object is the source and its player the player dealt the damage
    /// ("that player").
    Player,
    /// A player the trigger's `whose` accepts, or a planeswalker whose controller it accepts
    /// ("deals combat damage to a player or planeswalker"). The trigger's player is the player
    /// dealt the damage or the planeswalker's controller.
    PlayerOrPlaneswalker,
    /// A player the trigger's `whose` accepts, or any battle ("deals combat damage to a player or
    /// battle", "deals damage to an opponent or battle"). A battle counts whoever protects it: "a
    /// battle" says nothing of its controller or its protector. The trigger's player is the
    /// player dealt the damage or the battle's protector.
    PlayerOrBattle,
    /// A permanent the filter accepts ("deals combat damage to a creature", Voracious Cobra,
    /// Kashi-Tribe Warriors). The trigger's object is the damaged permanent, which an effect
    /// names as [`crate::Objects::TriggeredOn`] ("that creature"), and its player that
    /// permanent's controller. [`crate::Objects::This`] is still the source.
    Permanent(&'static Filter),
    /// The permanent the source spell targets, where the filter accepts it and the spell has no
    /// other target ("whenever an instant or sorcery spell you control that targets only a single
    /// creature deals damage to that creature", Imodane, the Pyrohammer). The number of targets
    /// is that of the different objects and players chosen ([CR 115.9c]): it "checks the number of
    /// different objects or players that were chosen as targets of that spell or ability when it
    /// was put on the stack", so two targets that are one creature count as one, and a target that
    /// is illegal by now still counts. The trigger's object and player are those of
    /// [`DealtTo::Permanent`].
    ///
    /// [CR 115.9c]: https://yawgatog.com/resources/magic-rules/#R1159c
    SoleTarget(&'static Filter),
}

/// What is exactly a number, for [`TriggerEvent::Exactly`]. Each number is what was dealt or lost
/// after replacement and prevention.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Exact {
    /// A source the subject accepts deals a player `whose` accepts this much damage
    /// ([`Trigger::deals_exactly_to_player`]).
    DamageToPlayer(u8),
    /// A source the subject accepts deals damage, and this much of it to some one permanent or
    /// player ([`Trigger::deals_exactly_to_any`]).
    DamageToAny(u8),
    /// "Match each final source and recipient event of exactly this size": a source the subject
    /// accepts deals this much damage to one permanent or player, once for each of them
    /// ([`Trigger::deals_exactly_to_each`]).
    DamageToEach(u8),
    /// A spell or ability that `by` control causes a player `whose` accepts to lose this much life
    /// ([`Trigger::effect_loses_exact_life`]).
    LifeLostToEffect { by: Players, n: u8 },
}

/// Who is dealt the damage, for [`TriggerEvent::IsDealtDamage`].
///
/// Damage that several sources deal at once is dealt by them together, as the rule for excess
/// damage reads it (see [CR 120.10]): "These abilities check after the permanent has been dealt
/// damage by one or more sources." So the first two forms see the total, once, and the third,
/// which names the source, sees each source on its own.
///
/// [CR 120.10]: https://yawgatog.com/resources/magic-rules/#R12010
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DamageTaker {
    /// A permanent the trigger's subject accepts ("whenever this creature is dealt damage",
    /// Boros Reckoner; "whenever enchanted creature is dealt damage"). Once per recipient
    /// for each simultaneous dealing, with the total.
    Permanent,
    /// A player the trigger's `whose` accepts ("whenever you're dealt damage"). Once per
    /// simultaneous dealing, with the total.
    Player,
    /// A player the trigger's `whose` accepts, once for each source the subject accepts
    /// ("whenever a creature deals damage to you", Dread; "whenever a source deals damage
    /// to you", Circle of Affliction).
    PlayerBySource,
    /// A permanent the trigger's subject accepts, once for each source that deals it damage
    /// ([`Trigger::is_dealt_damage_by_each_source`]).
    PermanentBySource,
    /// "Dealt damage by a matching source": [`DamageTaker::PermanentBySource`], once for each source
    /// that this filter accepts as it deals the damage ([`Trigger::dealt_by`]). Glyph of Life.
    PermanentByMatching(&'static Filter),
    /// A player the trigger's `whose` accepts or a permanent such a player controls, once for each
    /// source the subject accepts and each of them it damages
    /// ([`Trigger::deals_damage_to_or_permanent`]).
    PlayerOrPermanentBySource,
    /// A player the trigger's `whose` accepts, or a planeswalker such a player controls, once for
    /// each of them dealt damage in one dealing ("combat damage is dealt to you or a planeswalker
    /// you control", [`Trigger::player_or_planeswalker_dealt_damage`]).
    PlayerOrPlaneswalker,
    /// One or more players the trigger's `whose` accepts, once for each controller of the sources
    /// the subject accepts, however many sources and players there are
    /// ([`Trigger::sources_damage_players`]).
    PlayersByController,
}

impl DamageTaker {
    /// Whether the trigger's player is the controller of the source of the damage. Its object is
    /// that source, or empty for "one or more" sources ([`DamageTaker::PlayersByController`]).
    pub const fn names_the_sources_controller(self) -> bool {
        matches!(
            self,
            DamageTaker::PermanentBySource
                | DamageTaker::PermanentByMatching(_)
                | DamageTaker::PlayerOrPermanentBySource
                | DamageTaker::PlayersByController
        )
    }

    /// Whether each source of the damage dealt at one time is an occurrence of its own.
    pub const fn by_source(self) -> bool {
        matches!(self, DamageTaker::PlayerBySource) || self.names_the_sources_controller()
    }
}

impl TriggerEvent {
    /// Whether it is damage being dealt, whoever deals it or is dealt it.
    pub const fn is_damage(&self) -> bool {
        matches!(
            self,
            TriggerEvent::DealsDamage { .. }
                | TriggerEvent::IsDealtDamage { .. }
                | TriggerEvent::IsDealtDamageAtLeast(_)
                | TriggerEvent::CombatDamageBatch
                | TriggerEvent::CombatDamageBatchOrBattle
                | TriggerEvent::DealtExcessNoncombatDamage
                | TriggerEvent::DealtExcessDamage
                | TriggerEvent::Exactly(
                    Exact::DamageToPlayer(_) | Exact::DamageToAny(_) | Exact::DamageToEach(_)
                )
        )
    }

    /// Whether it is damage to "one or more" permanents, counted once for all of them
    /// ([`Trigger::deals_damage_to_one_or_more`]).
    pub const fn damages_one_or_more(&self) -> bool {
        matches!(
            self,
            TriggerEvent::DealsDamage {
                to: DealtTo::Permanent(_),
                at_least: Some(_),
                ..
            }
        )
    }
}

impl Trigger {
    /// "Whenever this deals damage."
    pub const DEALS_DAMAGE: Trigger =
        Trigger::deals_damage(Subject::This, Dealing::Any, DealtTo::Anything);
    /// "Whenever this deals combat damage."
    pub const DEALS_COMBAT_DAMAGE: Trigger =
        Trigger::deals_damage(Subject::This, Dealing::Combat, DealtTo::Anything);
    /// "Whenever this creature deals combat damage to a creature" (Voracious Cobra,
    /// Kashi-Tribe Warriors).
    pub const DEALS_COMBAT_DAMAGE_TO_A_CREATURE: Trigger = Trigger::deals_damage(
        Subject::This,
        Dealing::Combat,
        DealtTo::Permanent(&creature()),
    );
    /// "Whenever this deals combat damage to a player."
    pub const DEALS_COMBAT_DAMAGE_TO_A_PLAYER: Trigger =
        Trigger::deals_damage(Subject::This, Dealing::Combat, DealtTo::Player);
    /// "Whenever this deals damage to a player", combat damage or not.
    pub const DEALS_DAMAGE_TO_A_PLAYER: Trigger =
        Trigger::deals_damage(Subject::This, Dealing::Any, DealtTo::Player);
    /// "When this permanent deals damage to the player who cast [this spell]", of an ability that an
    /// instant or sorcery grants ([`crate::Face::grants`]). The effect keeps that player as it
    /// begins, so the ability is about them whoever controlled the spell as it resolved, and a copy
    /// that was not cast grants one that never triggers. Each spell that grants it grants an ability
    /// of its own. The trigger names the player as [`Players::ThatPlayer`]. Hellish Rebuke.
    pub const DEALS_DAMAGE_TO_THE_CASTER: Trigger =
        Trigger::DEALS_DAMAGE_TO_A_PLAYER.whose(Players::ThatPlayer);
    /// "Whenever this deals damage to an opponent."
    pub const DEALS_DAMAGE_TO_AN_OPPONENT: Trigger =
        Trigger::DEALS_DAMAGE_TO_A_PLAYER.whose(Players::EachOpponent);
    /// "Whenever this deals combat damage to a player or planeswalker."
    pub const DEALS_COMBAT_DAMAGE_TO_A_PLAYER_OR_PLANESWALKER: Trigger = Trigger::deals_damage(
        Subject::This,
        Dealing::Combat,
        DealtTo::PlayerOrPlaneswalker,
    );
    /// "Whenever this creature deals combat damage to a player or battle."
    pub const DEALS_COMBAT_DAMAGE_TO_A_PLAYER_OR_BATTLE: Trigger =
        Trigger::deals_damage(Subject::This, Dealing::Combat, DealtTo::PlayerOrBattle);

    /// Whether it is about the player who cast the spell that grants its ability
    /// ([`Trigger::DEALS_DAMAGE_TO_THE_CASTER`]).
    pub const fn is_about_the_caster(&self) -> bool {
        !self.delayed
            && matches!(self.whose, Players::ThatPlayer)
            && matches!(
                self.event,
                TriggerEvent::DealsDamage {
                    to: DealtTo::Player,
                    at_least: None,
                    ..
                }
            )
    }

    /// "Whenever [subject] deals [dealing] damage [to]" ([`TriggerEvent::DealsDamage`]), for
    /// any player: chain [`Trigger::whose`] to say which players a [`DealtTo::Player`],
    /// [`DealtTo::PlayerOrPlaneswalker`] or [`DealtTo::PlayerOrBattle`] recipient may be. Kashi-Tribe Warriors' "Whenever this
    /// creature deals combat damage to a creature, tap that creature" is
    /// [`Trigger::DEALS_COMBAT_DAMAGE_TO_A_CREATURE`]. With [`DealtTo::Anything`] it is
    /// [`Trigger::deals_in_all`].
    pub const fn deals_damage(subject: Subject, dealing: Dealing, to: DealtTo) -> Trigger {
        // With no recipient named, every recipient's damage is one event (see CR 510.2).
        let at_least = if matches!(to, DealtTo::Anything) {
            Some(1)
        } else {
            None
        };
        Trigger::of(
            TriggerEvent::DealsDamage {
                dealing,
                to,
                at_least,
                exactly_toughness: false,
            },
            subject,
        )
    }

    /// "Whenever a source you control deals noncombat damage to a creature equal to that
    /// creature's toughness" (Taii Wakeen, Perfect Shot): `to` accepts the creatures, and the
    /// damage is noncombat damage. The amount is what the source deals to that creature after
    /// replacement and prevention, excess included, and is compared with its toughness, not with
    /// what is left of it after damage marked before. The trigger's object is the creature.
    pub const fn deals_damage_equal_to_toughness(subject: Subject, to: &'static Filter) -> Trigger {
        Trigger::of(
            TriggerEvent::DealsDamage {
                dealing: Dealing::Noncombat,
                to: DealtTo::Permanent(to),
                at_least: None,
                exactly_toughness: true,
            },
            subject,
        )
    }

    /// "Whenever [subject] deals [n] or more damage", the total it deals at one time.
    pub const fn deals_at_least(subject: Subject, n: u8) -> Trigger {
        Trigger::of(
            TriggerEvent::DealsDamage {
                dealing: Dealing::Any,
                to: DealtTo::Anything,
                at_least: Some(n),
                exactly_toughness: false,
            },
            subject,
        )
    }

    /// "Whenever [subject] deals [n] or more damage to a player": what it deals to that player at one
    /// time, whatever else it damages. It triggers once for each player dealt that much, who is the
    /// trigger's player ("that player"). Chain [`Trigger::whose`] to say which players count.
    pub const fn deals_at_least_to_player(subject: Subject, n: u8) -> Trigger {
        Trigger::of(
            TriggerEvent::DealsDamage {
                dealing: Dealing::Any,
                to: DealtTo::Player,
                at_least: Some(n),
                exactly_toughness: false,
            },
            subject,
        )
    }

    /// "Whenever [subject] deals exactly [n] damage to [whose]" ([`Exact::DamageToPlayer`]): what
    /// one source deals to that player at one time, combat damage or not. The trigger's object is
    /// the source and its player the player dealt the damage. Sahir, Visitor in Darkness.
    ///
    /// # Panics
    ///
    /// If `n` is 0, since damage of 0 is not dealt.
    pub const fn deals_exactly_to_player(subject: Subject, n: u8, whose: Players) -> Trigger {
        assert!(n > 0, "0 damage is never dealt");
        Trigger::of(TriggerEvent::Exactly(Exact::DamageToPlayer(n)), subject).whose(whose)
    }

    /// The most that [`Trigger::deals_exactly_to_any`] can ask for: the rules keep which numbers of
    /// damage were dealt as the bits of 64.
    pub const MOST_EXACT_DAMAGE: u8 = 63;

    /// "Whenever [subject] deals exactly [n] damage to a permanent or player"
    /// ([`Exact::DamageToEach`]): what one source deals to one of them at one time, after every
    /// replacement, combat damage or not. Unlike [`Trigger::deals_exactly_to_any`] it triggers once
    /// for each permanent or player dealt that much. Its object is the permanent dealt the damage
    /// and its player that permanent's controller, or for a player there is no object and that is
    /// the player: [`crate::Recipients::DAMAGED`] is whichever of them it was. Ghyrson Starn,
    /// Kelermorph.
    ///
    /// # Panics
    ///
    /// If `n` is 0, since damage of 0 is not dealt.
    pub const fn deals_exactly_to_each(subject: Subject, n: u8) -> Trigger {
        assert!(n > 0, "0 damage is never dealt");
        Trigger::of(TriggerEvent::Exactly(Exact::DamageToEach(n)), subject)
    }

    /// "Whenever [subject] deals damage, if at least one permanent or player was dealt exactly [n]
    /// of that damage" ([`Exact::DamageToAny`]): once for all the damage the source deals at one
    /// time, however many were dealt that much and whatever the others were dealt. The "if" is part
    /// of the event, as what was dealt never changes ([CR 603.4]): "it checks the stated condition
    /// again as it resolves." The trigger's object is the source, its player the ability's
    /// controller and its amount all the damage. Matoc, Lavamancer.
    ///
    /// [CR 603.4]: https://yawgatog.com/resources/magic-rules/#R6034
    ///
    /// # Panics
    ///
    /// If `n` is 0 or more than [`Trigger::MOST_EXACT_DAMAGE`].
    pub const fn deals_exactly_to_any(subject: Subject, n: u8) -> Trigger {
        assert!(n > 0 && n <= Trigger::MOST_EXACT_DAMAGE);
        Trigger::of(TriggerEvent::Exactly(Exact::DamageToAny(n)), subject)
    }

    /// "Whenever a spell or ability [by] control causes [whose] to lose exactly [n] life"
    /// ([`Exact::LifeLostToEffect`]): once for each player and each loss. The spell or ability has
    /// them lose the life as it resolves, or pay it then. Damage is no such cause, although the
    /// player loses life to it ([CR 120.3a]): the source of the damage deals it. Nor is a cost of
    /// casting or activating. The trigger's player is the one who lost the life. Sahir, Visitor in
    /// Darkness.
    ///
    /// [CR 120.3a]: https://yawgatog.com/resources/magic-rules/#R1203a
    ///
    /// # Panics
    ///
    /// If `n` is 0, since losing 0 life is no event.
    pub const fn effect_loses_exact_life(by: Players, whose: Players, n: u8) -> Trigger {
        assert!(n > 0, "losing 0 life is no event");
        Trigger::of(
            TriggerEvent::Exactly(Exact::LifeLostToEffect { by, n }),
            Subject::A(Filter::Any),
        )
        .whose(whose)
    }

    /// "Whenever [subject] deals [dealing] damage", for any object the subject accepts: once for
    /// all the damage it deals at one time, with the total as the trigger's amount, whoever is
    /// dealt it ([CR 510.2]): "all combat damage that's been assigned is dealt simultaneously."
    /// Quilled Greatwurm's "Whenever a creature you control deals combat damage" triggers once
    /// for a creature with trample that damages its blocker and the player.
    ///
    /// [CR 510.2]: https://yawgatog.com/resources/magic-rules/#R5102
    pub const fn deals_in_all(subject: Subject, dealing: Dealing) -> Trigger {
        Trigger::deals_damage(subject, dealing, DealtTo::Anything)
    }

    /// "Whenever [subject] deals [dealing] damage to one or more [permanents]": once for all the
    /// damage it deals at one time, however many of them that damages and whoever else it damages
    /// ([CR 603.2c]): "An ability triggers only once each time its trigger event occurs." A first
    /// strike damage step and the regular one are two times. The effect can name neither those
    /// permanents nor the amount. Briarbridge Patrol's.
    ///
    /// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
    pub const fn deals_damage_to_one_or_more(
        subject: Subject,
        dealing: Dealing,
        permanents: &'static Filter,
    ) -> Trigger {
        Trigger::of(
            TriggerEvent::DealsDamage {
                dealing,
                to: DealtTo::Permanent(permanents),
                at_least: Some(1),
                exactly_toughness: false,
            },
            subject,
        )
    }

    /// "Whenever this creature is dealt damage" (Boros Reckoner, every enrage card).
    pub const IS_DEALT_DAMAGE: Trigger = Trigger::is_dealt_damage(Subject::This, false);

    /// "Whenever [subject] is dealt damage", or "is dealt combat damage" when `combat`:
    /// [`DamageTaker::Permanent`]. The trigger's object is the permanent dealt the damage, its
    /// player that permanent's controller and its amount the damage dealt to it at once, which
    /// an effect reads as [`crate::Amount::Carried`] ("that much"). Boros Reckoner's
    /// "Whenever this creature is dealt damage, it deals that much damage to any target." is
    /// [`Trigger::IS_DEALT_DAMAGE`], and Wall of Essence's "Whenever this creature is dealt
    /// combat damage, you gain that much life." is `is_dealt_damage(Subject::This, true)`.
    pub const fn is_dealt_damage(subject: Subject, combat: bool) -> Trigger {
        Trigger::of(
            TriggerEvent::IsDealtDamage {
                to: DamageTaker::Permanent,
                dealing: Dealing::from_combat_only(combat),
            },
            subject,
        )
    }

    /// "Whenever [subject] is dealt [n] or more damage" ([`TriggerEvent::IsDealtDamageAtLeast`]):
    /// the total it is dealt at one time, from however many sources. The trigger's object, player
    /// and amount are those of [`Trigger::is_dealt_damage`]. Innocent Bystander's "Whenever this
    /// creature is dealt 3 or more damage" is `is_dealt_at_least(Subject::This, 3)`.
    pub const fn is_dealt_at_least(subject: Subject, n: u8) -> Trigger {
        Trigger::of(TriggerEvent::IsDealtDamageAtLeast(n), subject)
    }

    /// "Whenever [whose] are dealt damage", or "dealt combat damage" when `combat`:
    /// [`DamageTaker::Player`]. The trigger's player is the player dealt the damage and its
    /// amount all the damage dealt to them at once. Its object is empty. Angelheart Vial's
    /// "Whenever you're dealt damage, you may put that many charge counters on this artifact."
    /// and Lich's "Whenever you're dealt damage, sacrifice that many nontoken permanents."
    pub const fn player_dealt_damage(whose: Players, combat: bool) -> Trigger {
        Trigger::player_dealt(whose, Dealing::from_combat_only(combat))
    }

    /// "Whenever [whose] is dealt [dealing] damage", once per player dealt damage in the
    /// same event, with the total dealt to that player. With [`Trigger::batched`] it is "whenever
    /// one or more [whose] are dealt [dealing] damage", once for all the players dealt damage in one
    /// event ([CR 603.2c]): "An ability triggers only once each time its trigger event occurs." Such
    /// an ability has no "that player" and no "that much". Master of Barbs is
    /// `player_dealt(Players::EachOpponent, Dealing::Noncombat).batched()`.
    ///
    /// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
    pub const fn player_dealt(whose: Players, dealing: Dealing) -> Trigger {
        Trigger::of(
            TriggerEvent::IsDealtDamage {
                to: DamageTaker::Player,
                dealing,
            },
            Subject::A(crate::Filter::Any),
        )
        .whose(whose)
    }

    /// Whether this is "whenever one or more [players] are dealt damage"
    /// ([`Trigger::player_dealt`] with [`Trigger::batched`]) or "whenever one or more [sources]
    /// deal damage to a player" ([`Trigger::deals_damage_to`] with it). Neither has one amount.
    pub const fn is_batched_player_damage(&self) -> bool {
        self.batched && matches!(self.event, TriggerEvent::IsDealtDamage { .. })
    }

    /// Whether this is "whenever one or more [sources] deal damage to a player", which has no one
    /// source ([`Trigger::deals_damage_to`] with [`Trigger::batched`]).
    pub const fn is_batched_by_source(&self) -> bool {
        self.batched
            && matches!(
                self.event,
                TriggerEvent::IsDealtDamage {
                    to: DamageTaker::PlayerBySource | DamageTaker::PlayersByController,
                    ..
                }
            )
    }

    /// Whether this is "whenever one or more [sources] deal damage to one or more [players]"
    /// ([`Trigger::sources_damage_players`]), whose effect may name all those players.
    pub const fn names_damaged_players(&self) -> bool {
        self.batched
            && matches!(
                self.event,
                TriggerEvent::IsDealtDamage {
                    to: DamageTaker::PlayersByController,
                    ..
                }
            )
    }

    /// "Whenever one or more [sources] deal [dealing] damage to one or more [whose]":
    /// [`DamageTaker::PlayersByController`]. It triggers once for each player who controls such
    /// sources, however many of them deal damage at one time and however many players they damage
    /// ([CR 603.2c]): "An ability triggers only once each time its trigger event occurs." So
    /// creatures of two players that deal damage together trigger it twice, and "the controller
    /// of those creatures" is one player.
    ///
    /// The trigger's player is that controller ([`Players::ThatPlayer`]), and
    /// [`Players::DamagedOpponents`] are the players dealt the damage. It has no one source and no
    /// one amount. Breeches, Brazen Plunderer, Malcolm, Keen-Eyed Navigator and Nelly Borca,
    /// Impulsive Accuser.
    ///
    /// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
    pub const fn sources_damage_players(
        sources: Filter,
        whose: Players,
        dealing: Dealing,
    ) -> Trigger {
        Trigger::of(
            TriggerEvent::IsDealtDamage {
                to: DamageTaker::PlayersByController,
                dealing,
            },
            Subject::A(sources),
        )
        .whose(whose)
        .batched()
    }

    /// "Whenever damage is dealt to [whose] or a planeswalker they control", or "combat damage"
    /// when `combat`:
    /// [`DamageTaker::PlayerOrPlaneswalker`]. It triggers once for each player and each
    /// planeswalker dealt damage in the same event, so simultaneous damage to you and to your
    /// planeswalker triggers it twice. The trigger's player is that player or the planeswalker's
    /// controller. Vengeful Pharaoh.
    pub const fn player_or_planeswalker_dealt_damage(whose: Players, combat: bool) -> Trigger {
        Trigger::of(
            TriggerEvent::IsDealtDamage {
                to: DamageTaker::PlayerOrPlaneswalker,
                dealing: Dealing::from_combat_only(combat),
            },
            Subject::A(crate::Filter::Any),
        )
        .whose(whose)
    }

    /// "Whenever [subject] deals combat damage", once for each combat damage step with all the
    /// damage it deals in it, to every recipient ([`crate::Amount::Carried`]): The Aetherspark's
    /// "put that many loyalty counters on The Aetherspark" ([`TriggerEvent::DealsDamage`]).
    pub const fn deals_combat_damage(subject: Subject) -> Trigger {
        Trigger::of(
            TriggerEvent::DealsDamage {
                dealing: Dealing::Combat,
                to: DealtTo::Anything,
                at_least: Some(1),
                exactly_toughness: false,
            },
            subject,
        )
    }

    /// "Whenever a creature deals combat damage to its owner" ([CR 108.3]): "The owner of a card
    /// in the game is the player who started the game with it in their deck." So the creature is
    /// one that another player controls, and damage to its controller, or to any other player, is
    /// not its owner's. The trigger's object is the creature and its player the owner. The Beast,
    /// Deathless Prince.
    ///
    /// [CR 108.3]: https://yawgatog.com/resources/magic-rules/#R1083
    pub const fn combat_damage_to_owner() -> Trigger {
        Trigger::deals_damage(Subject::A(creature()), Dealing::Combat, DealtTo::Player)
            .whose(Players::OwnerOf(Objects::TriggeredOn))
    }

    /// Whether this triggers on damage that its source deals to the source's owner
    /// ([`Trigger::combat_damage_to_owner`]).
    pub const fn damages_sources_owner(&self) -> bool {
        matches!(self.whose, Players::OwnerOf(Objects::TriggeredOn))
            && !self.delayed
            && matches!(
                self.event,
                TriggerEvent::DealsDamage {
                    to: DealtTo::Player,
                    ..
                }
            )
    }

    /// "Whenever [source] deals damage to [whose]", or "deals combat damage" when `combat`:
    /// [`DamageTaker::PlayerBySource`]. It triggers once for each source that `source`
    /// accepts, even when several deal damage at once. The trigger's object is that source,
    /// which an effect names as [`crate::Objects::TriggeredOn`] ("it"), its player the player
    /// dealt the damage, and its amount the damage that source dealt.
    ///
    /// Dread filters the source to creatures and sets `whose` to [`Players::You`].
    /// It passes `false` for `combat` to include noncombat damage and destroys the
    /// source with [`crate::Objects::TriggeredOn`].
    ///
    /// Circle of Affliction's "Whenever a source of the chosen color deals damage to you" has a
    /// source filter, and `Subject::A(Filter::Any)` is "a source".
    ///
    /// With [`Trigger::batched`] it is "whenever one or more [sources] deal damage to [whose]",
    /// once for each player dealt damage in one event, however many sources deal it
    /// ([CR 603.2c]): "An ability triggers only once each time its trigger event occurs." Combat
    /// damage in one step is one event, and so is the damage of one instruction. Such an ability
    /// has a "that player" but no one source and no one amount. The Thing, Ben Grimm. For combat
    /// damage alone, [`Trigger::combat_damage_batch`] also carries the sources and the amount.
    ///
    /// [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
    pub const fn deals_damage_to(source: Subject, whose: Players, combat: bool) -> Trigger {
        Trigger::of(
            TriggerEvent::IsDealtDamage {
                to: DamageTaker::PlayerBySource,
                dealing: Dealing::from_combat_only(combat),
            },
            source,
        )
        .whose(whose)
    }

    /// "Whenever a source deals damage to [subject]", or "deals combat damage" when `combat`:
    /// [`DamageTaker::PermanentBySource`]. It triggers once for each source, even when several
    /// deal damage at once ([CR 120.1]): "An object that deals damage is the source of that
    /// damage." The trigger's object is that source ([`crate::Objects::TriggeredOn`]), its player
    /// the source's controller, and its amount the damage that source dealt. Rona, Tolarian
    /// Obliterator's "Whenever a source deals damage to Rona, that source's controller exiles a
    /// card from their hand at random."
    ///
    /// [CR 120.1]: https://yawgatog.com/resources/magic-rules/#R1201
    pub const fn is_dealt_damage_by_each_source(subject: Subject, combat: bool) -> Trigger {
        Trigger::of(
            TriggerEvent::IsDealtDamage {
                to: DamageTaker::PermanentBySource,
                dealing: Dealing::from_combat_only(combat),
            },
            subject,
        )
    }

    /// "Dealt damage by a matching source": [`Trigger::is_dealt_damage_by_each_source`] of the sources
    /// that `sources` accepts, read as each deals the damage: "Whenever that creature is dealt damage
    /// by an attacking creature this turn, you gain that much life." The filter is read for the
    /// ability's controller, and of a source that has left as it last existed (see CR 608.2h). Glyph
    /// of Life.
    #[must_use]
    pub const fn dealt_by(self, sources: &'static Filter) -> Trigger {
        let TriggerEvent::IsDealtDamage {
            to: DamageTaker::PermanentBySource,
            dealing,
        } = self.event
        else {
            panic!("Trigger::dealt_by is of damage counted by its source");
        };
        Trigger {
            event: TriggerEvent::IsDealtDamage {
                to: DamageTaker::PermanentByMatching(sources),
                dealing,
            },
            ..self
        }
    }

    /// "Whenever [source] deals damage to [whose] or a permanent [whose] control", or "deals
    /// combat damage" when `combat`: [`DamageTaker::PlayerOrPermanentBySource`]. It triggers once
    /// for each source and each player or permanent that source damages, so a spell that damages
    /// you and two creatures you control triggers it three times. The trigger's object is that
    /// source ([`crate::Objects::TriggeredOn`]), its player the source's controller, and its
    /// amount the damage. Elesh Norn's "Whenever a source an opponent controls deals damage to
    /// you or a permanent you control".
    pub const fn deals_damage_to_or_permanent(
        source: Subject,
        whose: Players,
        combat: bool,
    ) -> Trigger {
        Trigger::of(
            TriggerEvent::IsDealtDamage {
                to: DamageTaker::PlayerOrPermanentBySource,
                dealing: Dealing::from_combat_only(combat),
            },
            source,
        )
        .whose(whose)
    }

    /// "Whenever one or more [creatures] are dealt excess noncombat damage"
    /// ([`TriggerEvent::DealtExcessNoncombatDamage`]), as on Magmatic Galleon.
    pub const fn dealt_excess_noncombat_damage(creatures: Filter) -> Trigger {
        Trigger::of(
            TriggerEvent::DealtExcessNoncombatDamage,
            Subject::A(creatures),
        )
        .batched()
    }

    /// "Whenever [a creature] is dealt excess noncombat damage"
    /// ([`TriggerEvent::DealtExcessNoncombatDamage`]), as on Fall of Cair Andros. The filter may
    /// accept planeswalkers too, as Toralf, God of Fury's "a creature or planeswalker" does.
    /// Carries the excess damage as [`crate::Amount::Carried`].
    pub const fn a_creature_dealt_excess_noncombat_damage(creature: Filter) -> Trigger {
        Trigger::of(
            TriggerEvent::DealtExcessNoncombatDamage,
            Subject::A(creature),
        )
    }

    /// "Whenever [a permanent] is dealt excess damage", combat damage or not
    /// ([`TriggerEvent::DealtExcessDamage`]), as on Aegar, the Freezing Flame. It triggers once for
    /// each such permanent and each time damage is dealt, for what all the sources deal it at once
    /// ([CR 120.10]): "If those sources together dealt an amount of damage to a creature greater
    /// than lethal damage, excess damage equal to the difference was dealt to that creature. If
    /// those sources together dealt an amount of damage to a planeswalker greater than that
    /// planeswalker's loyalty before the damage was dealt, excess damage equal to the difference was
    /// dealt to that planeswalker." The trigger's object is the permanent, and its amount the excess
    /// damage ([`crate::Amount::Carried`]).
    ///
    /// [CR 120.10]: https://yawgatog.com/resources/magic-rules/#R12010
    pub const fn is_dealt_excess_damage(permanent: Filter) -> Trigger {
        Trigger::of(TriggerEvent::DealtExcessDamage, Subject::A(permanent))
    }

    /// "Whenever damage that would be dealt to [players] is prevented"
    /// ([`TriggerEvent::DamagePreventedTo`]), whatever prevented it. It triggers once for each such
    /// player and each effect that prevents some of the damage, for all that the effect prevents of
    /// what the sources would deal that player at once ([CR 615.13]): "Some triggered abilities trigger when damage
    /// that would be dealt is prevented. Such an ability triggers each time a prevention effect is
    /// applied to one or more simultaneous damage events and prevents some or all of that damage."
    /// The trigger's player is the one who would have been dealt it, and its amount what was
    /// prevented ([`crate::Amount::Carried`]). Damage that can't be prevented and damage replaced by
    /// something else are none of it. Selfless Squire.
    ///
    /// [CR 615.13]: https://yawgatog.com/resources/magic-rules/#R61513
    pub const fn damage_prevented_to(players: Players) -> Trigger {
        Trigger::of(
            TriggerEvent::DamagePreventedTo(players),
            Subject::A(Filter::Any),
        )
    }

    /// "Whenever one or more opponents lose life" ([`TriggerEvent::OpponentsLostLifeTogether`]):
    /// once for a simultaneous loss by any number of opponents.
    pub const fn opponents_lost_life_together() -> Trigger {
        Trigger::of(
            TriggerEvent::OpponentsLostLifeTogether,
            Subject::A(Filter::Any),
        )
        .whose(Players::EachOpponent)
    }

    /// "Whenever one or more [creatures] deal combat damage to one or more [players]"
    /// ([`TriggerEvent::CombatDamageToPlayersTogether`]): one event across all players dealt
    /// combat damage in this combat damage step.
    pub const fn combat_damage_to_players_together(
        players: Players,
        creatures: &'static Filter,
    ) -> Trigger {
        Trigger::of(
            TriggerEvent::CombatDamageToPlayersTogether(creatures),
            Subject::A(*creatures),
        )
        .whose(players)
    }

    /// "Whenever your opponents are dealt combat damage" ([`TriggerEvent::OpponentsHitTogether`]):
    /// one event per simultaneous combat damage step to any opponents, carrying all dealing
    /// sources.
    pub const fn opponents_hit_together() -> Trigger {
        Trigger::of(TriggerEvent::OpponentsHitTogether, Subject::A(Filter::Any))
            .whose(Players::EachOpponent)
    }
}
