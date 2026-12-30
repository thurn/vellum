//! Replacements of the damage that would be dealt to a player or to the permanent with the
//! ability.

use super::{AddedToken, DamageMatch, Replaced, Replacement, Rewrite};
use crate::counter::CounterKind;
use crate::effect::{Amount, Objects, Players, Recipients};
use crate::filter::Filter;
use crate::index::AbilityIx;

impl Rewrite {
    /// Whether it prevents a counted amount of damage, by itself or if its controller chooses to.
    pub const fn prevents_counted(&self) -> bool {
        matches!(
            self,
            Rewrite::PreventCounted(_)
                | Rewrite::PreventCountedPerSource(_)
                | Rewrite::MayPreventCounted(_)
        )
    }
}

impl Replacement {
    /// "If a source would deal damage to a permanent or player, it deals [N times] that damage
    /// to that permanent or player instead." (Furnace of Rath)
    pub const fn multiplies_damage(n: u8) -> Replacement {
        Replacement {
            replaces: Replaced::Damage(&DamageMatch::ANY),
            rewrite: Rewrite::Multiply(n),
        }
    }

    /// "If [a source] would deal damage to [a recipient], it deals that much damage minus N to
    /// that [recipient] instead." (Lashknife Barrier), of the damage `matching` accepts: a
    /// replacement ([CR 614.1a]), "Effects that use the word 'instead' are replacement
    /// effects.", and no prevention. So it also lessens damage that can't be prevented, nothing
    /// that triggers on damage being prevented sees it, and it applies once to each source and
    /// recipient, leaving none of damage no greater than N.
    ///
    /// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
    pub const fn deals_less(matching: &'static DamageMatch, n: u8) -> Replacement {
        Replacement {
            replaces: Replaced::Damage(matching),
            rewrite: Rewrite::Minus(n),
        }
    }

    /// "Prevent all damage that would be dealt to [players]" (Glacial Chasm, Solitary
    /// Confinement), "you" being the permanent's controller.
    pub const fn prevents_damage_to(players: Players) -> Replacement {
        Replacement {
            replaces: Replaced::DamageTo(players),
            rewrite: Rewrite::PreventAll,
        }
    }

    /// "Prevent all damage that would be dealt to [recipients] by [sources]": the damage
    /// `matching` accepts, each time it would be dealt ([CR 615.1]): "Some continuous effects
    /// are prevention effects." A `source` of [`Filter::Chosen`] with
    /// [`crate::ChosenKind::CardName`] is a source with the name the permanent chose as it
    /// entered (Gideon's Intervention).
    ///
    /// [CR 615.1]: https://yawgatog.com/resources/magic-rules/#R6151
    pub const fn prevents_damage_matching(matching: &'static DamageMatch) -> Replacement {
        Replacement {
            replaces: Replaced::Damage(matching),
            rewrite: Rewrite::PreventAll,
        }
    }

    /// "If damage would be dealt to [this permanent], prevent that damage and put that many
    /// [kind] counters on it." (Anti-Venom, Horrifying Healer)
    pub const fn prevents_damage_for_counters(kind: CounterKind) -> Replacement {
        Replacement {
            replaces: Replaced::DamageToThis,
            rewrite: Rewrite::PreventAndAddCounters(kind),
        }
    }

    /// "If noncombat damage would be dealt to [this permanent], prevent that damage. Put a [kind]
    /// counter on [this permanent] for each 1 damage prevented this way." (Stormwild Capridor)
    /// Damage that can't be prevented gives no counters ([CR 615.12]): "any additional effects
    /// they have will take place", and here none was prevented.
    ///
    /// [CR 615.12]: https://yawgatog.com/resources/magic-rules/#R61512
    pub const fn prevents_noncombat_damage_for_counters(kind: CounterKind) -> Replacement {
        Replacement {
            replaces: Replaced::NoncombatDamageToThis,
            rewrite: Rewrite::PreventAndAddCounters(kind),
        }
    }

    /// "If a source would deal damage to [players], prevent that damage and put a [kind] counter on
    /// [this permanent]." ([`Rewrite::PreventAndPutCounter`]), "you" being the permanent's
    /// controller. (Nine Lives)
    pub const fn prevents_damage_for_a_counter(players: Players, kind: CounterKind) -> Replacement {
        Replacement {
            replaces: Replaced::DamageTo(players),
            rewrite: Rewrite::PreventAndPutCounter(kind),
        }
    }

    /// "If [a source] would deal [damage] to [a recipient], prevent that damage and put a [kind]
    /// counter on [this permanent]." ([`Rewrite::PreventAndPutCounter`]), of the damage `matching`
    /// accepts. (Ironscale Hydra)
    pub const fn prevents_damage_matching_for_a_counter(
        matching: &'static DamageMatch,
        kind: CounterKind,
    ) -> Replacement {
        Replacement {
            replaces: Replaced::Damage(matching),
            rewrite: Rewrite::PreventAndPutCounter(kind),
        }
    }

    /// "If damage would be dealt to this permanent while it has a [kind] counter on it,
    /// prevent that damage and remove a [kind] counter from it" (see CR 615.5 and CR 615.12).
    pub const fn prevents_damage_remove_one_counter(kind: CounterKind) -> Replacement {
        Replacement {
            replaces: Replaced::DamageToThis,
            rewrite: Rewrite::PreventAndRemoveOneCounter(kind),
        }
    }

    /// "If this creature would be dealt damage, prevent that damage and remove a [kind] counter
    /// from it": the damage is prevented even with no such counter left to remove
    /// ([`Rewrite::PreventAlwaysAndRemoveOneCounter`]). One counter is removed for all the damage
    /// dealt at one time, however much that is (see CR 615.5). (Unbreathing Horde)
    pub const fn prevents_damage_always_remove_one_counter(kind: CounterKind) -> Replacement {
        Replacement {
            replaces: Replaced::DamageToThis,
            rewrite: Rewrite::PreventAlwaysAndRemoveOneCounter(kind),
        }
    }

    /// "If damage would be dealt to this creature while it has a counter on it, prevent
    /// that damage and remove that many counters from it." The ability at `then` triggers
    /// when one or more are removed this way ([`Rewrite::PreventAndRemoveCounters`]).
    pub const fn prevents_damage_removing_counters(kind: CounterKind, then: u8) -> Replacement {
        Replacement {
            replaces: Replaced::DamageToThis,
            rewrite: Rewrite::PreventAndRemoveCounters(kind, Some(AbilityIx::new(then))),
        }
    }

    /// "If damage would be dealt to this creature while it has a [kind] counter on it, prevent
    /// that damage and remove that many [kind] counters from it.", with nothing that triggers on
    /// it ([`Rewrite::PreventAndRemoveCounters`]). (Polukranos, Unchained)
    pub const fn prevents_damage_removing_that_many(kind: CounterKind) -> Replacement {
        Replacement {
            replaces: Replaced::DamageToThis,
            rewrite: Rewrite::PreventAndRemoveCounters(kind, None),
        }
    }

    /// "If damage would be dealt to this creature, prevent that damage and remove that many [kind]
    /// counters from it": prevents all the damage even with no such counter left to remove
    /// ([`Rewrite::PreventAndRemoveUpTo`]). (Protean Hydra)
    pub const fn prevents_damage_removing_up_to_that_many(kind: CounterKind) -> Replacement {
        Replacement {
            replaces: Replaced::DamageToThis,
            rewrite: Rewrite::PreventAndRemoveUpTo(kind),
        }
    }

    /// "For each 1 damage that would be dealt to this creature, if it has a [kind] counter on it,
    /// remove one and prevent that 1 damage" ([`Rewrite::PreventOnePerCounterRemoved`]). (Rock
    /// Hydra)
    pub const fn prevents_one_damage_per_counter_removed(kind: CounterKind) -> Replacement {
        Replacement {
            replaces: Replaced::DamageToThis,
            rewrite: Rewrite::PreventOnePerCounterRemoved(kind),
        }
    }

    /// "If damage would be dealt to this creature, prevent that damage, remove that many [kind]
    /// counters from it, and create that many [tokens]"
    /// ([`Rewrite::PreventRemoveAndCreateTokens`]). As many tokens are created as there was damage,
    /// even with fewer counters to remove, and also for damage that can't be prevented, which is
    /// dealt ([CR 615.12]): "any additional effects they have will take place". The card must
    /// list the token among those it creates. (Sekki, Seasons' Guide)
    ///
    /// [CR 615.12]: https://yawgatog.com/resources/magic-rules/#R61512
    pub const fn prevents_damage_for_removal_and_tokens(
        kind: CounterKind,
        token: &'static crate::CardDef,
    ) -> Replacement {
        Replacement {
            replaces: Replaced::DamageToThis,
            rewrite: Rewrite::PreventRemoveAndCreateTokens(kind, AddedToken(token)),
        }
    }

    /// "If damage would be dealt to this creature while it has a [remove] counter on it, prevent
    /// that damage, remove that many [remove] counters from it, then give each player a [give]
    /// counter for each [remove] counter removed this way"
    /// ([`Rewrite::PreventRemoveAndDistribute`]). Damage greater than the number of counters gives
    /// only as many as were removed. Damage that can't be prevented is dealt, and removes and gives
    /// counters all the same ([CR 615.12]): "any additional effects they have will take place".
    /// (Bloatfly Swarm)
    ///
    /// [CR 615.12]: https://yawgatog.com/resources/magic-rules/#R61512
    pub const fn prevents_damage_giving_each_player(
        remove: CounterKind,
        give: CounterKind,
    ) -> Replacement {
        Replacement {
            replaces: Replaced::DamageToThis,
            rewrite: Rewrite::PreventRemoveAndDistribute { remove, give },
        }
    }

    /// "If damage would be dealt to [this permanent], prevent that damage. When damage is prevented
    /// this way, [effect]" ([`Rewrite::PreventAndTrigger`]), `then` being the place on the face of
    /// the [`crate::Trigger::REFLEXIVE`] ability with that effect. (Phyrexian Vindicator)
    pub const fn prevents_damage_then(then: u8) -> Replacement {
        Replacement {
            replaces: Replaced::DamageToThis,
            rewrite: Rewrite::PreventAndTrigger(AbilityIx::new(then)),
        }
    }

    /// "If [a source] would deal damage to [a recipient], prevent [n] of that damage"
    /// ([`Rewrite::Prevent`]), of the damage `matching` accepts: combat damage or not, and each time
    /// such a source would deal some ([CR 615.1]): "Some continuous effects are prevention
    /// effects." Two permanents that say it prevent twice as much, and damage that can't be
    /// prevented is dealt in full (see CR 615.12). Valkmira, Protector's Shield.
    ///
    /// [CR 615.1]: https://yawgatog.com/resources/magic-rules/#R6151
    pub const fn prevents_some_damage(matching: &'static DamageMatch, n: u8) -> Replacement {
        Replacement {
            replaces: Replaced::Damage(matching),
            rewrite: Rewrite::Prevent(n),
        }
    }

    /// "If [a source] would deal damage to [a recipient], prevent X of that damage, where X is
    /// [amount]" ([`Rewrite::PreventCounted`]), of the damage `matching` accepts. The amount is
    /// counted as each source would deal damage, with the controller of the permanent with the
    /// ability as "you", before any damage of that time is dealt. For 0 it does nothing. Shield of
    /// the Avatar counts the creatures you control.
    pub const fn prevents_counted_damage(
        matching: &'static DamageMatch,
        amount: &'static Amount,
    ) -> Replacement {
        Replacement {
            replaces: Replaced::Damage(matching),
            rewrite: Rewrite::PreventCounted(amount),
        }
    }

    /// "If [a source] would deal combat damage to [a player] and/or one or more [permanents], prevent
    /// X of that damage, where X is [amount]" ([`Rewrite::PreventCountedPerSource`]), of the combat
    /// damage `matching` accepts: X for each source at one time, however many it deals damage to. The
    /// amount is counted as for [`Replacement::prevents_counted_damage`]. The controller of the
    /// permanent with the ability chooses which of the damage of one source is prevented first (see
    /// [CR 615.7]). Two permanents that say it prevent twice as much. Cover of Winter.
    ///
    /// [CR 615.7]: https://yawgatog.com/resources/magic-rules/#R6157
    pub const fn prevents_counted_damage_of_each_source(
        matching: &'static DamageMatch,
        amount: &'static Amount,
    ) -> Replacement {
        Replacement {
            replaces: Replaced::Damage(matching),
            rewrite: Rewrite::PreventCountedPerSource(amount),
        }
    }

    /// "If [a source] would deal damage to [a player], you may prevent X of that damage, where X is
    /// [amount]" ([`Rewrite::MayPreventCounted`]), of the damage `matching` accepts, whose
    /// recipients are players. The amount is counted as for
    /// [`Replacement::prevents_counted_damage`]. "You" is the controller of the permanent with the
    /// ability, whoever would be dealt the damage, and is asked once for each source and each
    /// player it would deal damage to, each time it would. Nobody is asked where X is 0 or the
    /// damage can't be prevented (see CR 615.12). Battletide Alchemist.
    pub const fn may_prevent_counted_damage(
        matching: &'static DamageMatch,
        amount: &'static Amount,
    ) -> Replacement {
        assert!(
            matches!(matching.to, Some(crate::Recipients::Players(_))),
            "the question names the player who would be dealt the damage"
        );
        Replacement {
            replaces: Replaced::Damage(matching),
            rewrite: Rewrite::MayPreventCounted(amount),
        }
    }

    /// "If [a source] would deal damage to [a recipient], prevent all but [n] of that damage"
    /// ([`Rewrite::PreventAllBut`]), of the damage `matching` accepts, for each such source and each
    /// such recipient by itself ([CR 615.1]): "Some continuous effects are prevention effects." Two
    /// permanents that say it prevent no more than one does, and damage that can't be prevented is
    /// dealt in full (see CR 615.12). (Temple Altisaur)
    ///
    /// [CR 615.1]: https://yawgatog.com/resources/magic-rules/#R6151
    pub const fn prevents_all_but(matching: &'static DamageMatch, n: u8) -> Replacement {
        Replacement {
            replaces: Replaced::Damage(matching),
            rewrite: Rewrite::PreventAllBut(n),
        }
    }

    /// "If [a source] would deal [damage] to [a permanent], put that many [kind] counters on that
    /// permanent instead" ([`Rewrite::AsCounters`]), of the damage `matching` accepts, whose
    /// recipients are permanents. The controller of the permanent with the ability puts them. No
    /// damage is dealt, so nothing that asks for damage finds any: lifelink gains no life. It is
    /// no prevention effect, so it applies to damage that can't be prevented too. (Soul-Scar
    /// Mage)
    pub const fn damage_as_counters(
        matching: &'static DamageMatch,
        kind: CounterKind,
    ) -> Replacement {
        Replacement {
            replaces: Replaced::Damage(matching),
            rewrite: Rewrite::AsCounters(kind),
        }
    }

    /// "If damage would be dealt to you, put that many [kind] counters on this enchantment instead"
    /// ([`Rewrite::AsCountersOnThis`]), of the damage `matching` accepts. Damage dealt at the same
    /// time puts its counters at once. No damage is dealt, and it is no prevention effect, so it
    /// applies to damage that can't be prevented too. (Force Bubble)
    pub const fn damage_as_counters_on_this(
        matching: &'static DamageMatch,
        kind: CounterKind,
    ) -> Replacement {
        Replacement {
            replaces: Replaced::Damage(matching),
            rewrite: Rewrite::AsCountersOnThis(kind),
        }
    }

    /// "If [a source] would deal damage to [a recipient], prevent that damage and [players] each
    /// mill that many cards" ([`Rewrite::PreventAndMill`]), of the damage `matching` accepts, as
    /// The Mindskinner says of a source you control and an opponent.
    pub const fn prevents_damage_to_mill(
        matching: &'static DamageMatch,
        players: Players,
    ) -> Replacement {
        Replacement {
            replaces: Replaced::Damage(matching),
            rewrite: Rewrite::PreventAndMill(players),
        }
    }

    /// "If damage would be dealt to [a recipient], prevent that damage. You gain life equal to the
    /// damage prevented this way" ([`Rewrite::PreventAndGainLife`]), of the damage `matching`
    /// accepts. (Purity)
    pub const fn prevents_damage_to_gain_life(matching: &'static DamageMatch) -> Replacement {
        Replacement {
            replaces: Replaced::Damage(matching),
            rewrite: Rewrite::PreventAndGainLife,
        }
    }

    /// "If damage would be dealt to [a creature], prevent that damage. Put a [kind] counter on that
    /// creature for each 1 damage prevented this way"
    /// ([`Rewrite::PreventAndAddCountersToDamaged`]), of the damage `matching` accepts, whose
    /// recipients are permanents. (Vigor)
    pub const fn prevents_damage_for_counters_on_damaged(
        matching: &'static DamageMatch,
        kind: CounterKind,
    ) -> Replacement {
        Replacement {
            replaces: Replaced::Damage(matching),
            rewrite: Rewrite::PreventAndAddCountersToDamaged(kind),
        }
    }

    /// "If [a source] would deal damage to [a creature], prevent that damage and that creature's
    /// owner shuffles it into their library" ([`Rewrite::PreventAndShuffleIntoLibrary`]), of the
    /// damage `matching` accepts, whose recipients are permanents. (Weeping Angel)
    pub const fn prevents_damage_to_shuffle(matching: &'static DamageMatch) -> Replacement {
        Replacement {
            replaces: Replaced::Damage(matching),
            rewrite: Rewrite::PreventAndShuffleIntoLibrary,
        }
    }

    /// "If [a source] would deal damage to [a recipient], prevent that damage. Create a [token] for
    /// each 1 damage prevented this way" ([`Rewrite::PreventAndCreateTokens`]), of the damage
    /// `matching` accepts. The card must list the token among those it creates. (Hostility)
    pub const fn prevents_damage_for_tokens(
        matching: &'static DamageMatch,
        token: &'static crate::CardDef,
    ) -> Replacement {
        Replacement {
            replaces: Replaced::Damage(matching),
            rewrite: Rewrite::PreventAndCreateTokens(AddedToken(token)),
        }
    }

    /// "If damage would be dealt to [a recipient], prevent that damage and [players] mill [`times`
    /// that many] cards" ([`Rewrite::PreventAndMillTimes`]), of the damage `matching` accepts, as
    /// Angel of Suffering says of damage to you and twice that many cards. Damage that can't be
    /// prevented is dealt, and the cards are milled all the same ([CR 615.12]): "any additional
    /// effects they have will take place."
    ///
    /// [CR 615.12]: https://yawgatog.com/resources/magic-rules/#R61512
    pub const fn prevents_damage_to_mill_times(
        matching: &'static DamageMatch,
        players: Players,
        times: u8,
    ) -> Replacement {
        Replacement {
            replaces: Replaced::Damage(matching),
            rewrite: Rewrite::PreventAndMillTimes { players, times },
        }
    }

    /// "If a source would deal [n] or less damage to [a recipient], prevent that damage"
    /// ([`Rewrite::PreventAllIfAtMost`]), of the damage `matching` accepts. Each source is judged by
    /// itself, by what it would deal as this is applied: 2 damage of each of two sources is
    /// prevented where `n` is 3, and 2 damage that is doubled first is dealt. Damage that can't be
    /// prevented is dealt (see CR 615.12). Callous Giant.
    pub const fn prevents_damage_up_to(matching: &'static DamageMatch, n: u8) -> Replacement {
        Replacement {
            replaces: Replaced::Damage(matching),
            rewrite: Rewrite::PreventAllIfAtMost(n),
        }
    }

    /// "If a source would deal [more than `n`] damage to [a recipient], that source deals [n] damage
    /// to it instead" ([`Rewrite::AtMost`]), of the damage `matching` accepts. "4 or more" is an `n`
    /// of 3. It prevents nothing, so it applies to damage that can't be prevented too ([CR 614.1a]):
    /// "Effects that use the word “instead” are replacement effects." Divine Presence.
    ///
    /// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
    pub const fn limits_damage_to(matching: &'static DamageMatch, n: u8) -> Replacement {
        Replacement {
            replaces: Replaced::Damage(matching),
            rewrite: Rewrite::AtMost(n),
        }
    }

    /// "Prevent all damage that would be dealt to a creature by another creature if they share a
    /// color" ([`Rewrite::PreventAllIfSharesColor`]), of the damage to permanents that `matching`
    /// accepts. The colors are those the two have as the damage would be dealt, and a source that has
    /// left had the colors it last had (see CR 608.2h). Something colorless shares no color with
    /// anything ([CR 105.2c]): "A colorless object has no color." The source is a permanent other
    /// than the one dealt the damage. Well-Laid Plans.
    ///
    /// [CR 105.2c]: https://yawgatog.com/resources/magic-rules/#R1052c
    pub const fn prevents_damage_sharing_color(matching: &'static DamageMatch) -> Replacement {
        Replacement {
            replaces: Replaced::Damage(matching),
            rewrite: Rewrite::PreventAllIfSharesColor,
        }
    }

    /// "If [a source] would deal damage to [a recipient], it deals that damage to its controller
    /// instead" ([`Rewrite::DealtToSourceController`]), a redirection effect (see CR 614.9) of the
    /// damage `matching` accepts. The source stays the same, and damage that can't be prevented is
    /// redirected too. Damage that the source would deal its own controller stays as it is. Harsh
    /// Judgment.
    pub const fn redirects_damage_to_source_controller(
        matching: &'static DamageMatch,
    ) -> Replacement {
        Replacement {
            replaces: Replaced::Damage(matching),
            rewrite: Rewrite::DealtToSourceController,
        }
    }

    /// "If [a source] would deal damage to [a recipient], prevent half that damage, rounded up"
    /// ([`Rewrite::PreventHalfRoundedUp`]), of the damage `matching` accepts.
    pub const fn prevents_half_damage_matching(matching: &'static DamageMatch) -> Replacement {
        Replacement {
            replaces: Replaced::Damage(matching),
            rewrite: Rewrite::PreventHalfRoundedUp,
        }
    }

    /// "If [a source] would deal damage to [a recipient], it deals half that damage, rounded down, to
    /// that permanent or player instead" ([`Rewrite::HalveRoundedDown`]), of the damage `matching`
    /// accepts. 1 damage becomes none. It prevents nothing, so it halves damage that can't be
    /// prevented too. Two permanents that say it halve the damage twice. (Ghosts of the Innocent)
    pub const fn halves_damage_matching(matching: &'static DamageMatch) -> Replacement {
        Replacement {
            replaces: Replaced::Damage(matching),
            rewrite: Rewrite::HalveRoundedDown,
        }
    }

    /// "If combat damage would be dealt to this creature, prevent that damage and exile that many
    /// cards from the top of your library" ([`Rewrite::PreventAndExileTop`]).
    pub const fn prevents_combat_damage_and_exiles_top() -> Replacement {
        Replacement {
            replaces: Replaced::Damage(&DamageMatch {
                source: Filter::Any,
                to: Some(Recipients::Permanents(Objects::This)),
                combat: Some(true),
            }),
            rewrite: Rewrite::PreventAndExileTop,
        }
    }

    /// "If damage would be dealt to [players], prevent that damage. Exile a card from your graveyard
    /// for each 1 damage prevented this way" ([`Rewrite::PreventAndExileFromGraveyard`]). The
    /// controller of the permanent with the ability chooses the cards immediately after the damage
    /// would have been dealt ([CR 615.5]): "The prevention takes place at the time the original event
    /// would have happened; the rest of the effect takes place immediately afterward." They exile
    /// their whole graveyard where it holds fewer cards, and all the damage is prevented all the
    /// same. Damage that can't be prevented is dealt, and as none was "prevented this way" no card is
    /// exiled for it. (Immortal Coil)
    ///
    /// [CR 615.5]: https://yawgatog.com/resources/magic-rules/#R6155
    pub const fn prevents_damage_and_exiles_from_graveyard(
        matching: &'static DamageMatch,
    ) -> Replacement {
        Replacement {
            replaces: Replaced::Damage(matching),
            rewrite: Rewrite::PreventAndExileFromGraveyard,
        }
    }

    /// "If damage would be dealt to you, exile that many cards from your graveyard instead. If you
    /// can't, you lose the game" ([`Rewrite::ExileGraveyardOrLose`]), of the damage `matching`
    /// accepts. The controller of the permanent with the ability chooses the cards. The damage that
    /// several sources would deal at the same time exiles one total of cards. Where the graveyard
    /// holds fewer, all of them are exiled and that player loses the game ([CR 614.1a]): "Effects that
    /// use the word “instead” are replacement effects." It prevents nothing, so it applies to damage
    /// that can't be prevented too, and as no damage is dealt, lifelink gains no life. (Nefarious Lich)
    ///
    /// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
    pub const fn damage_exiles_from_graveyard_or_loses(
        matching: &'static DamageMatch,
    ) -> Replacement {
        Replacement {
            replaces: Replaced::Damage(matching),
            rewrite: Rewrite::ExileGraveyardOrLose,
        }
    }

    /// "If [a source] would deal [damage] to [a player], instead that player mills that many cards"
    /// ([`Rewrite::InsteadDamagedPlayerMills`]), of the damage `matching` accepts, whose recipients
    /// are players. See [CR 614.1a]: "Effects that use the word 'instead' are replacement effects."
    /// It prevents nothing, so it applies to damage that can't be prevented too, and as no damage is
    /// dealt, lifelink gains no life. (Undead Alchemist)
    ///
    /// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
    pub const fn damage_to_player_mills(matching: &'static DamageMatch) -> Replacement {
        Replacement {
            replaces: Replaced::Damage(matching),
            rewrite: Rewrite::InsteadDamagedPlayerMills,
        }
    }

    /// "If [this permanent] would deal [damage] to a player, instead put that many [kind] counters
    /// on [this permanent] and that player mills that many cards"
    /// ([`Rewrite::CountersOnThisAndDamagedPlayerMills`]), of the damage `matching` accepts, whose
    /// source is the permanent with the ability and whose recipients are players. It is one
    /// replacement, so both happen or neither, and otherwise it is as
    /// [`Replacement::damage_to_player_mills`]. (Szadek, Lord of Secrets)
    pub const fn damage_to_player_for_counters_and_mill(
        matching: &'static DamageMatch,
        kind: CounterKind,
    ) -> Replacement {
        Replacement {
            replaces: Replaced::Damage(matching),
            rewrite: Rewrite::CountersOnThisAndDamagedPlayerMills(kind),
        }
    }

    /// "If damage would be dealt to [this permanent], sacrifice that many permanents instead."
    /// ([`Rewrite::InsteadSacrificePermanents`]) See [CR 614.1a]: "Effects that use the word
    /// 'instead' are replacement effects." It prevents nothing, so it applies to damage that can't
    /// be prevented too, and as no damage is dealt, lifelink gains no life. The permanent's
    /// controller chooses among all the permanents they control, this one included, and sacrifices
    /// all of them where they control no more than that many. For damage that several sources would
    /// deal at one time they sacrifice once, as many as all of it. (Dralnu, Lich Lord)
    ///
    /// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
    pub const fn damage_to_this_sacrifices() -> Replacement {
        Replacement {
            replaces: Replaced::DamageToThis,
            rewrite: Rewrite::InsteadSacrificePermanents,
        }
    }

    /// "If this creature would deal damage to a player, prevent that damage. This creature's
    /// controller and that player each draw half that many cards, rounded down."
    /// ([`Rewrite::PreventAndBothDrawHalf`]), of the damage `matching` accepts, whose source is
    /// the permanent with the ability and whose recipients are players.
    pub const fn prevents_damage_and_both_draw_half(matching: &'static DamageMatch) -> Replacement {
        Replacement {
            replaces: Replaced::Damage(matching),
            rewrite: Rewrite::PreventAndBothDrawHalf,
        }
    }

    /// "If a source would deal damage to this creature, prevent that damage. The source's controller
    /// draws cards equal to the damage prevented this way."
    /// ([`Rewrite::PreventAndSourceControllerDraws`]) A source with no controller, such as a cycled
    /// card, has its owner draw. Each player draws once for all that their sources would deal at one
    /// time.
    pub const fn prevents_damage_and_source_controller_draws() -> Replacement {
        Replacement {
            replaces: Replaced::DamageToThis,
            rewrite: Rewrite::PreventAndSourceControllerDraws,
        }
    }

    /// "If damage would be dealt to [this permanent], prevent that damage and an opponent of your
    /// choice gains control of it." ([`Rewrite::PreventAndGiveToOpponent`]) The opponent gains
    /// control as soon as the damage is prevented, before the spell or ability that would deal it
    /// does anything more. Khârn the Betrayer.
    pub const fn prevents_damage_and_gives_to_opponent() -> Replacement {
        Replacement {
            replaces: Replaced::DamageToThis,
            rewrite: Rewrite::PreventAndGiveToOpponent,
        }
    }

    /// "If damage would be dealt to [this permanent], instead that damage is dealt, but all other
    /// damage already dealt to it is healed." ([`Rewrite::DealAndClearPriorDamage`]) Damage that
    /// several sources deal at the same time is one event (see CR 510.2), so none of it is healed:
    /// only what was marked before. It prevents nothing, so it applies to damage that can't be
    /// prevented too.
    pub const DAMAGE_HEALS_PRIOR: Replacement = Replacement {
        replaces: Replaced::DamageToThis,
        rewrite: Rewrite::DealAndClearPriorDamage,
    };

    /// "If damage dealt to [a planeswalker `matching` accepts] would result in all loyalty counters
    /// on it being removed, instead all but one of those counters are removed"
    /// ([`Rewrite::LeaveOneLoyalty`]). See [CR 614.1a]: "Effects that use the word 'instead' are
    /// replacement effects." It prevents no damage: what the damage does besides, such as
    /// lifelink, still happens.
    ///
    /// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
    pub const fn leave_one_loyalty(matching: &'static Filter) -> Replacement {
        Replacement {
            replaces: Replaced::AllLoyaltyFromDamage(matching),
            rewrite: Rewrite::LeaveOneLoyalty,
        }
    }

    /// "Damage that would reduce your life total to less than [n] reduces it to [n] instead"
    /// ([`Rewrite::DamageLifeFloor`]), "you" being the controller of the permanent or emblem with
    /// the ability. See [CR 614.1a]: "Effects that use the word 'instead' are replacement
    /// effects." It prevents no damage: only the life the damage has its player lose changes. A
    /// life total that is already below `n` is reduced as usual, and so is one that something
    /// other than damage reduces.
    ///
    /// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
    pub const fn damage_life_floor(n: u8) -> Replacement {
        Replacement {
            replaces: Replaced::DamageTo(Players::You),
            rewrite: Rewrite::DamageLifeFloor(n),
        }
    }

    /// "All damage that would be dealt to [players] is dealt to [objects] instead"
    /// ([`Rewrite::DealtTo`]), "you" being the permanent's controller: With Great Power's
    /// "All damage that would be dealt to you is dealt to enchanted creature instead."
    pub const fn redirects_damage(players: Players, to: Objects) -> Replacement {
        Replacement {
            replaces: Replaced::DamageTo(players),
            rewrite: Rewrite::DealtTo(to),
        }
    }

    /// "All damage that would be dealt to [the permanents `matching` accepts] is dealt to its
    /// controller instead" ([`Rewrite::DealtToItsController`]): Treacherous Link, of the enchanted
    /// creature.
    pub const fn redirects_damage_to_its_controller(matching: &'static DamageMatch) -> Replacement {
        Replacement {
            replaces: Replaced::Damage(matching),
            rewrite: Rewrite::DealtToItsController,
        }
    }

    /// "All damage that would be dealt to [the recipients `matching` accepts] is dealt to
    /// [objects] instead" ([`Rewrite::DealtTo`]), of permanents as well as of players: Ancient
    /// Adamantoise's "All damage that would be dealt to you and other permanents you control is
    /// dealt to this creature instead." One source's damage to several of them is dealt as one
    /// amount.
    pub const fn redirects_damage_matching(
        matching: &'static DamageMatch,
        to: Objects,
    ) -> Replacement {
        Replacement {
            replaces: Replaced::Damage(matching),
            rewrite: Rewrite::DealtTo(to),
        }
    }
}
