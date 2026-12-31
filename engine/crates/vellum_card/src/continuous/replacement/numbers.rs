//! Replacements of how many of something there are, and of what else happens with them: more
//! cards milled, more life gained, more counters, one more token, coins that come up heads,
//! and a scry before an explore.

use super::{Replaced, Replacement, Rewrite};
use crate::Amount;
use crate::characteristics::{Subtype, Types};
use crate::counter::CounterKind;
use crate::definition::CardDef;
use crate::effect::Objects;
use crate::effect::Players;
use crate::filter::Filter;

/// The token a replacement of token creation adds ([`Rewrite::PlusToken`]). Two are the same
/// when they are the same static, as a [`CardDef`] has no equality of its own; the hash is of
/// its name, so an address never changes the hash between runs.
#[derive(Clone, Copy, Debug)]
pub struct AddedToken(pub &'static CardDef);

impl PartialEq for AddedToken {
    fn eq(&self, other: &AddedToken) -> bool {
        std::ptr::eq(self.0, other.0)
    }
}

impl Eq for AddedToken {}

impl std::hash::Hash for AddedToken {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        self.0.name.hash(h);
    }
}

impl crate::Ability {
    /// The tokens this ability lets its controller create instead of others
    /// ([`Rewrite::MayCreateInstead`]).
    pub fn tokens_instead(&self) -> &'static [AddedToken] {
        match self.replacement() {
            Some(&Replacement {
                rewrite: Rewrite::MayCreateInstead(tokens),
                ..
            }) => tokens,
            _ => &[],
        }
    }
}

impl Replacement {
    /// "If an effect would create one or more tokens under [players'] control, it creates
    /// [rewrite] instead." (Parallel Lives)
    pub const fn tokens_created(players: Players, rewrite: Rewrite) -> Replacement {
        Replacement {
            replaces: Replaced::Tokens {
                players,
                first_each_turn: false,
                of: None,
            },
            rewrite,
        }
    }

    /// "If one or more [kind] counters would be put on [a permanent the filter accepts], [rewrite]
    /// instead", with `kind` `None` for counters of any kind. With `only_effects`, only counters
    /// an effect puts: "If an effect would put one or more counters on a permanent you
    /// control" (Doubling Season), and not those of a cost such as a loyalty ability's.
    /// Hardened Scales has `only_effects` false. "That many minus one" is [`Rewrite::Minus`], and
    /// with none left no counters are put. When two replacements of the same counters
    /// rewrite the number differently, the controller of the permanent chooses which applies
    /// first, whoever controls their sources (see CR 616.1).
    pub const fn counters_put(
        objects: &'static Filter,
        kind: Option<CounterKind>,
        only_effects: bool,
        rewrite: Rewrite,
    ) -> Replacement {
        Replacement {
            replaces: Replaced::Counters {
                objects,
                kind,
                only_effects,
                by: None,
                players: None,
            },
            rewrite,
        }
    }

    /// Whether this changes only the counters put on the permanent that has the ability: "If one or
    /// more +1/+1 counters would be put on Mowu". Such an effect also applies as that permanent
    /// enters with counters, and one about a group of permanents that includes it does not
    /// ([CR 614.12]): "Such effects may come from the permanent itself if they affect only that
    /// permanent (as opposed to a general subset of permanents that includes it)."
    ///
    /// [CR 614.12]: https://yawgatog.com/resources/magic-rules/#R61412
    pub const fn is_of_its_own_counters(&self) -> bool {
        matches!(
            self.replaces,
            Replaced::Counters {
                objects: Filter::OneOf(Objects::This),
                ..
            }
        )
    }

    /// "If [players] would get one or more [kind] counters, they get [rewrite] instead": Izzet
    /// Generatorium's "If you would get one or more {E} (energy counters), you get that many plus
    /// one {E} instead" ([CR 614.1a]): "Effects that use the word “instead” are replacement
    /// effects." It replaces counters a player gets, whoever gives them, and never those put on a
    /// permanent.
    ///
    /// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
    pub const fn counters_got(
        players: Players,
        kind: CounterKind,
        rewrite: Rewrite,
    ) -> Replacement {
        Replacement {
            replaces: Replaced::Counters {
                objects: &Filter::Not(&Filter::Any),
                kind: Some(kind),
                only_effects: false,
                by: None,
                players: Some(players),
            },
            rewrite,
        }
    }

    /// "If you would put one or more counters on a permanent or player, [rewrite] instead":
    /// counters of every kind, put by an effect, a cost or a rule, each kind rewritten on
    /// its own. The player affected, or the controller of the permanent affected, orders
    /// this with other replacements
    /// ([CR 616.1](https://yawgatog.com/resources/magic-rules/#R6161)): "the affected
    /// object's controller (or its owner if it has no controller) or the affected player
    /// chooses one to apply".
    pub const fn counters_you_put(
        objects: &'static Filter,
        players: Players,
        rewrite: Rewrite,
    ) -> Replacement {
        Replacement::counters_put_by(Players::You, objects, players, rewrite)
    }

    /// [`Replacement::counters_you_put`] of the counters that `by` put: "If an opponent would put
    /// one or more counters on a permanent or player, they put half that many of each of those
    /// kinds of counters on that permanent or player instead, rounded down" (Vorinclex, Monstrous
    /// Raider). An object that enters with counters has them put by its controller, unless the
    /// effect says who does ([CR 122.6a]): "If the effect doesn't specify a player, the object's
    /// controller puts those counters on it."
    ///
    /// [CR 122.6a]: https://yawgatog.com/resources/magic-rules/#R1226a
    pub const fn counters_put_by(
        by: Players,
        objects: &'static Filter,
        players: Players,
        rewrite: Rewrite,
    ) -> Replacement {
        Replacement {
            replaces: Replaced::Counters {
                objects,
                kind: None,
                only_effects: false,
                by: Some(by),
                players: Some(players),
            },
            rewrite,
        }
    }

    /// "If [players] would mill one or more cards, they mill that many cards plus N instead."
    /// (The Water Crystal). An instruction to mill no cards mills none
    /// ([CR 614.7]): "If a replacement effect would replace an event, but that event never
    /// happens, the replacement effect simply doesn't do anything." It applies once to each
    /// player an instruction has mill, whatever has them mill: an effect, a cost or dredge.
    ///
    /// [CR 614.7]: https://yawgatog.com/resources/magic-rules/#R6147
    pub const fn mills_plus(players: Players, n: u8) -> Replacement {
        Replacement {
            replaces: Replaced::Mill(players),
            rewrite: Rewrite::Plus(n),
        }
    }

    /// "If [players] would mill one or more cards, they mill [N times] that many cards instead."
    /// (Bruvac the Grandiloquent). It applies as [`Replacement::mills_plus`] does, and the player
    /// milling chooses the order of the two ([CR 616.1]): "the affected player chooses one to
    /// apply".
    ///
    /// [CR 616.1]: https://yawgatog.com/resources/magic-rules/#R6161
    pub const fn multiplies_milling(players: Players, n: u8) -> Replacement {
        Replacement {
            replaces: Replaced::Mill(players),
            rewrite: Rewrite::Multiply(n),
        }
    }

    /// "If [players] would gain life, they gain [N times] that much life instead." (The Wind
    /// Crystal, Boon Reflection). It applies to each gain, damage dealt by a source with
    /// lifelink among them ([CR 119.10]): "Such abilities are treated as though they are
    /// written, “If a source would cause [a player] to gain life, . . . .” If a player gains 0
    /// life, no life gain event would occur, and these effects won’t apply."
    ///
    /// [CR 119.10]: https://yawgatog.com/resources/magic-rules/#R11910
    pub const fn multiplies_life_gained(players: Players, n: u8) -> Replacement {
        Replacement {
            replaces: Replaced::GainLife(players),
            rewrite: Rewrite::Multiply(n),
        }
    }

    /// "If [players] would gain life, they gain that much life plus [n] instead." (Angel of
    /// Vitality). It applies once to each gain, and the player chooses the order of it and a
    /// multiplier ([CR 616.1]): "the affected player chooses one to apply".
    ///
    /// [CR 616.1]: https://yawgatog.com/resources/magic-rules/#R6161
    pub const fn plus_life_gained(players: Players, n: u8) -> Replacement {
        Replacement {
            replaces: Replaced::GainLife(players),
            rewrite: Rewrite::Plus(n),
        }
    }

    /// "If [players] would gain life, that player loses that much life instead." (Tainted Remedy).
    /// Replaces each life gain event with a life loss of the same amount ([CR 614.1a],
    /// [CR 616.1]).
    ///
    /// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
    /// [CR 616.1]: https://yawgatog.com/resources/magic-rules/#R6161
    pub const fn lose_instead_of_gain(players: Players) -> Replacement {
        Replacement {
            replaces: Replaced::GainLife(players),
            rewrite: Rewrite::LoseThatMuchLife,
        }
    }

    /// "If a spell or ability would cause its controller to gain life, that player loses that much
    /// life instead." (Rain of Gore). It replaces each such gain of every player as
    /// [`Replacement::lose_instead_of_gain`] does, and leaves alone what a player gains by the
    /// lifelink of combat damage or because of another player's spell or ability.
    pub const LOSE_INSTEAD_OF_OWN_GAIN: Replacement = Replacement {
        replaces: Replaced::GainLifeByOwnSpellOrAbility,
        rewrite: Rewrite::LoseThatMuchLife,
    };

    /// "If [players] would gain life, that player gains no life instead." (Sulfuric Vortex). It is a
    /// replacement effect ([CR 614.1a]), unlike a rule that a player can't gain life (see CR 119.7),
    /// so the player gaining the life may apply another replacement of the gain first (see CR 616.1).
    ///
    /// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
    pub const fn gains_no_life(players: Players) -> Replacement {
        Replacement {
            replaces: Replaced::GainLife(players),
            rewrite: Rewrite::GainNoLife,
        }
    }

    /// "If [players] would gain life, draw that many cards instead." (Nefarious Lich). Each life gain
    /// event is replaced by one instruction to draw ([CR 614.6]): "If an event is replaced, it never
    /// happens." Where something has the player gain life instead of one of those draws, this does not
    /// replace that gain again ([CR 614.5]): "A replacement effect doesn't invoke itself repeatedly".
    ///
    /// [CR 614.5]: https://yawgatog.com/resources/magic-rules/#R6145
    /// [CR 614.6]: https://yawgatog.com/resources/magic-rules/#R6146
    pub const fn draws_instead_of_gaining(players: Players) -> Replacement {
        Replacement {
            replaces: Replaced::GainLife(players),
            rewrite: Rewrite::DrawInstead,
        }
    }

    /// "If you would put one or more [kind] counters on [a permanent the filter accepts], put
    /// [rewrite] on it instead" (Prairie Dog): whatever has you put them, an effect, a cost or a
    /// rule, and on a permanent that you would have enter with them too ([CR 122.6]): "This refers
    /// to putting counters on that object while it's on the battlefield and also to an object
    /// that's given counters as it enters the battlefield." Counters that another player puts
    /// keep their number, which tells it from [`Replacement::counters_put`].
    ///
    /// [CR 122.6]: https://yawgatog.com/resources/magic-rules/#R1226
    pub const fn counters_you_put_on(
        objects: &'static Filter,
        kind: CounterKind,
        rewrite: Rewrite,
    ) -> Replacement {
        Replacement {
            replaces: Replaced::Counters {
                objects,
                kind: Some(kind),
                only_effects: false,
                by: Some(Players::You),
                players: None,
            },
            rewrite,
        }
    }

    /// [`Replacement::counters_you_put_on`] for counters of every kind, each rewritten on its own:
    /// "If you would put one or more counters on a permanent you control, put that many plus one of
    /// each of those kinds of counters on that permanent instead." (Doc Samson, Super
    /// Psychiatrist)
    pub const fn any_counters_you_put_on(
        objects: &'static Filter,
        rewrite: Rewrite,
    ) -> Replacement {
        Replacement {
            replaces: Replaced::Counters {
                objects,
                kind: None,
                only_effects: false,
                by: Some(Players::You),
                players: None,
            },
            rewrite,
        }
    }

    /// "If [players] would lose life, they lose [N times] that much life instead." (Bloodletter
    /// of Aclazotz). It applies to each loss. Damage causes one ([CR 120.3a]): "Damage dealt to
    /// a player by a source without infect causes that player to lose that much life." The
    /// damage itself keeps its number. So does a payment of life ([CR 119.4]): "If a player pays
    /// life, the payment is subtracted from their life total; in other words, the player loses
    /// that much life."
    ///
    /// [CR 119.4]: https://yawgatog.com/resources/magic-rules/#R1194
    /// [CR 120.3a]: https://yawgatog.com/resources/magic-rules/#R1203a
    pub const fn multiplies_life_lost(players: Players, n: u8) -> Replacement {
        Replacement {
            replaces: Replaced::LoseLife(players),
            rewrite: Rewrite::Multiply(n),
        }
    }

    /// "You gain life rather than lose life from radiation." (Strong, the Brutish Thespian). It
    /// replaces only the life that the triggered ability of rad counters would have the
    /// permanent's controller lose ([CR 729.1a]), so the cards are milled and the counters removed
    /// all the same. Two permanents that say it gain the life once ([CR 614.6]): "If an event is
    /// replaced, it never happens."
    ///
    /// [CR 614.6]: https://yawgatog.com/resources/magic-rules/#R6146
    /// [CR 729.1a]: https://yawgatog.com/resources/magic-rules/#R7291a
    pub const GAINS_LIFE_FROM_RADIATION: Replacement = Replacement {
        replaces: Replaced::RadiationLoss,
        rewrite: Rewrite::GainThatMuchLife,
    };

    /// "If one or more [types] tokens would be created under [players'] control, [N times] that many
    /// of those tokens are created instead." (Ojer Taq, Deepest Foundation). It replaces the
    /// creation of tokens that have one of the types, by what they copy or the effect says they
    /// are, and multiplies those alone: tokens of other kinds that the same effect creates keep
    /// their number. A token that another replacement effect adds may be one of them
    /// ([CR 616.1f]): "Once the chosen effect has been applied, this process is repeated".
    ///
    /// [CR 616.1f]: https://yawgatog.com/resources/magic-rules/#R6161f
    pub const fn multiplies_tokens_of(types: Types, players: Players, n: u8) -> Replacement {
        Replacement {
            replaces: Replaced::Tokens {
                players,
                first_each_turn: false,
                of: Some(types),
            },
            rewrite: Rewrite::Multiply(n),
        }
    }

    /// "If one or more tokens would be created under [players'] control, those tokens plus a
    /// [token] are created instead." (Quina, Qu Gourmet). The added token is created with the others: tapped
    /// or attacking as they are. It has none of the abilities the effect gives them.
    pub const fn plus_token(players: Players, token: &'static CardDef) -> Replacement {
        Replacement::tokens_created(players, Rewrite::PlusToken(AddedToken(token)))
    }

    /// "If one or more tokens would be created under [players'] control, those tokens plus that
    /// many [token]s are created instead." (Chatterfang, Squirrel General). "That many" counts
    /// every token the event creates as the effect applies, those another effect added among
    /// them.
    pub const fn plus_token_each(players: Players, token: &'static CardDef) -> Replacement {
        Replacement::tokens_created(players, Rewrite::PlusTokenEach(AddedToken(token)))
    }

    /// "If you would create a [subtype] token, instead create one of each." (Academy
    /// Manufactor). Each token with one of the `subtypes` becomes one of each of `tokens`.
    pub const fn tokens_become_one_of_each(
        subtypes: &'static [Subtype],
        tokens: &'static [AddedToken],
    ) -> Replacement {
        Replacement {
            replaces: Replaced::TokensOfSubtypes(subtypes),
            rewrite: Rewrite::ReplaceWithTokens(tokens),
        }
    }

    /// "If a modular triggered ability would put one or more +1/+1 counters on [objects], that
    /// many plus N +1/+1 counters are put on it instead." (Zabaz, the Glimmerwasp). Modular's
    /// triggered ability is [`crate::Ability::modular_dies`] (see CR 702.43a).
    pub const fn plus_modular_counters(objects: &'static Filter, n: u8) -> Replacement {
        Replacement {
            replaces: Replaced::ModularCounters(objects),
            rewrite: Rewrite::Plus(n),
        }
    }

    /// "[This permanent] enters with your choice of a [kind] counter or a [kind] counter on
    /// it" (Tizerus Charger, "escapes with": see CR 702.138c). Its controller chooses as it
    /// enters (see CR 614.12a).
    pub const fn enters_with_choice_of_counters(kinds: &'static [CounterKind]) -> Replacement {
        Replacement::this_enters(Rewrite::EntersWithChoiceOfCounters(kinds))
    }

    /// "This creature enters with your choice of [count] different counters on it from among
    /// [kinds]" (Grimdancer). Its controller picks that many different kinds as it enters (see
    /// CR 614.12a), and it enters with one counter of each.
    pub const fn enters_with_counter_choice(
        kinds: &'static [CounterKind],
        count: u8,
    ) -> Replacement {
        Replacement::this_enters(Rewrite::EntersWithCounterChoice { kinds, count })
    }

    /// "For each creature card exiled this way, this creature enters with a +2/+0, +1/+1, or +0/+2
    /// counter on it." (Frankenstein's Monster): `count` counters, each of a kind among `kinds` that
    /// the permanent's controller chooses as it enters (see CR 614.12a).
    pub const fn enters_with_chosen_counters(
        kinds: &'static [CounterKind],
        count: &'static Amount,
    ) -> Replacement {
        Replacement::this_enters(Rewrite::EntersWithChosenCounters { kinds, count })
    }

    /// "If [players] would create one or more [types] tokens, instead create those tokens plus an
    /// additional [token]." (Worldwalker Helm). One token of one of the types among those created
    /// together is enough, and the replacement adds one token however many there are. The added
    /// token arrives as one that [`Replacement::plus_token`] adds.
    pub const fn plus_token_to(
        players: Players,
        types: Types,
        token: &'static CardDef,
    ) -> Replacement {
        Replacement::tokens_created(players, Rewrite::PlusTokenTo(types, AddedToken(token)))
    }

    /// "If [players] would create one or more [subtype] tokens, instead create those tokens plus an
    /// additional [token]." (Xorn): [`Replacement::plus_token_to`] for tokens of a subtype, by what
    /// they copy or the effect says they are. Two permanents that say it add a token each.
    pub const fn plus_token_to_subtype(
        players: Players,
        subtype: Subtype,
        token: &'static CardDef,
    ) -> Replacement {
        Replacement {
            replaces: Replaced::TokensOfSubtype { players, subtype },
            rewrite: Rewrite::PlusToken(AddedToken(token)),
        }
    }

    /// "If you would create one or more tokens, you may instead create that many [tokens] or that
    /// many [tokens]" ([`Rewrite::MayCreateInstead`]). The player chooses among `tokens` and the
    /// tokens the effect would create, once for everything it creates at the same time, and
    /// tokens of several kinds all become the one chosen. How many there are stays, and how they
    /// arrive: tapped, attacking or with counters. The card lists the tokens among those it
    /// creates ([`crate::CardDef::tokens`]). Jinnie Fay, Jetmir's Second.
    pub const fn may_create_instead(tokens: &'static [AddedToken]) -> Replacement {
        Replacement::tokens_created(Players::You, Rewrite::MayCreateInstead(tokens))
    }

    /// "If [a permanent the filter accepts] would explore, instead it explores, then it
    /// explores again." Each such effect applies once to the event and to the explores that
    /// replace it ([CR 614.5]): "A replacement effect doesn’t invoke itself repeatedly; it
    /// gets only one opportunity to affect an event or any modified events that may replace
    /// that event". So two of them give four explores. Topography Tracker.
    ///
    /// [CR 614.5]: https://yawgatog.com/resources/magic-rules/#R6145
    pub const fn explores_twice(objects: &'static Filter) -> Replacement {
        Replacement {
            replaces: Replaced::Explore(objects),
            rewrite: Rewrite::ExploreTwice,
        }
    }

    /// "If [a permanent the filter accepts] would explore, instead you scry [n], then that
    /// creature explores." (Twists and Turns). It applies once to each time a permanent
    /// explores ([CR 614.5]): "A replacement effect doesn’t invoke itself repeatedly; it gets
    /// only one opportunity to affect an event". Two such effects give two scries before one
    /// explore, and several exploring permanents have a scry each. Whether the filter accepts a
    /// permanent that has left is read from its last known information (see CR 701.44c).
    ///
    /// [CR 614.5]: https://yawgatog.com/resources/magic-rules/#R6145
    pub const fn scries_before_exploring(objects: &'static Filter, n: u8) -> Replacement {
        Replacement {
            replaces: Replaced::Explore(objects),
            rewrite: Rewrite::ScryFirst(n),
        }
    }

    /// "If [players] would scry a number of cards, [they] scry that many cards plus [n] instead."
    /// (Kenessos, Priest of Thassa). It applies once to each scry ([CR 614.5]): "A replacement
    /// effect doesn’t invoke itself repeatedly; it gets only one opportunity to affect an event or
    /// any modified events that may replace that event." Two such effects each add their cards. A
    /// scry of 0 is no event to replace (see CR 701.22b).
    ///
    /// [CR 614.5]: https://yawgatog.com/resources/magic-rules/#R6145
    pub const fn scries_plus(players: Players, n: u8) -> Replacement {
        Replacement {
            replaces: Replaced::Scry(players),
            rewrite: Rewrite::Plus(n),
        }
    }

    /// "If [players] would scry a number of cards, draw that many cards instead." (Eligeth,
    /// Crossroads Augur). The draws replace the whole scry, so nothing that triggers on scrying
    /// does, and a scry of 0 is no event to replace (see CR 701.22b). The player scrying chooses
    /// whether it or an effect that adds cards applies first ([CR 616.1]).
    ///
    /// [CR 616.1]: https://yawgatog.com/resources/magic-rules/#R6161
    pub const fn draws_instead_of_scrying(players: Players) -> Replacement {
        Replacement {
            replaces: Replaced::Scry(players),
            rewrite: Rewrite::DrawInstead,
        }
    }

    /// "If [a permanent the filter accepts] would connive, instead you draw [n cards], then that
    /// creature connives." (Leader, Super-Genius). It applies once to each time a permanent
    /// connives ([CR 614.5]): "A replacement effect doesn’t invoke itself repeatedly; it gets
    /// only one opportunity to affect an event". "Connives N" is one event, so it gives one draw,
    /// and a creature that connives 0 has no event to replace (see CR 701.50e). Whether the filter
    /// accepts a permanent that has left is read from its last known information (see CR 701.50b).
    ///
    /// [CR 614.5]: https://yawgatog.com/resources/magic-rules/#R6145
    pub const fn draws_before_conniving(objects: &'static Filter, n: u8) -> Replacement {
        Replacement {
            replaces: Replaced::Connive(objects),
            rewrite: Rewrite::DrawFirst(n),
        }
    }

    /// "If [players] would proliferate, they proliferate [N times] instead" (Tekuthal, Inquiry
    /// Dominus). Each of the times is a proliferation of its own, with its own choices, and an
    /// ability that triggers on proliferating triggers for each. Two such effects multiply
    /// ([CR 614.5]): "A replacement effect doesn’t invoke itself repeatedly; it gets only one
    /// opportunity to affect an event or any modified events that may replace that event."
    ///
    /// [CR 614.5]: https://yawgatog.com/resources/magic-rules/#R6145
    pub const fn multiplies_proliferating(players: Players, n: u8) -> Replacement {
        Replacement {
            replaces: Replaced::Proliferate(players),
            rewrite: Rewrite::Multiply(n),
        }
    }

    /// "[Objects] enter untapped", from a permanent already on the battlefield (The Wandering
    /// Minstrel's "Lands you control enter untapped.", Archelos, Lagoon Mystic). An object that
    /// would enter tapped, by its own ability or by the effect that puts it onto the
    /// battlefield, enters untapped ([CR 614.12]): "Some replacement effects modify how a
    /// permanent enters the battlefield. ... Such effects may come from the permanent itself if
    /// they affect only that permanent ... They may also come from other sources."
    ///
    /// [CR 614.12]: https://yawgatog.com/resources/magic-rules/#R61412
    pub const fn enter_untapped(objects: &'static Filter) -> Replacement {
        Replacement {
            replaces: Replaced::Enters {
                objects,
                not_cast: false,
            },
            rewrite: Rewrite::EntersUntapped,
        }
    }

    /// "If [players] would flip one or more coins, those coins come up heads and [they] win
    /// those flips." With [`Replacement::first_each_turn`], "The first time you flip one or
    /// more coins each turn, those coins come up heads and you win those flips." (Edgar, King
    /// of Figaro). It applies to a flip that no player wins or loses too, whose coin comes up
    /// heads ([CR 705.3]): "An effect may state that a coin flip has a certain result and/or
    /// that a certain player wins a coin flip. In that case, ignore the actual results of that
    /// flip and use the indicated results instead."
    ///
    /// [CR 705.3]: https://yawgatog.com/resources/magic-rules/#R7053
    pub const fn wins_flips(players: Players) -> Replacement {
        Replacement {
            replaces: Replaced::CoinFlips {
                players,
                first_each_turn: false,
            },
            rewrite: Rewrite::WinFlips,
        }
    }

    /// "If [players] would flip a coin, instead flip two coins and ignore one." It replaces each
    /// coin by itself ([CR 614.6]): "If an event is replaced, it never happens. A modified event
    /// occurs instead". So an instruction to flip two coins has two pairs flipped, and one of each
    /// pair ignored. A second such ability replaces each of the two coins again, which leaves one
    /// of four. The player who flips chooses which to ignore once every coin has landed. Krark's
    /// Thumb.
    ///
    /// [CR 614.6]: https://yawgatog.com/resources/magic-rules/#R6146
    pub const fn flips_two_ignoring_one(players: Players) -> Replacement {
        Replacement {
            replaces: Replaced::CoinFlips {
                players,
                first_each_turn: false,
            },
            rewrite: Rewrite::FlipTwoIgnoreOne,
        }
    }

    /// "If [players] would face a villainous choice, they face that choice an additional time."
    /// ([CR 701.55c]): "A replacement effect may replace an instruction to face a villainous choice
    /// with an instruction to face that choice some number of additional times. In that case, the
    /// entire process described in rule 701.55a is performed for that player the appropriate number
    /// of times one at a time." So the player sees what the first answer did before they answer
    /// again, and may answer differently. Each such ability applies once ([CR 614.5]): "A replacement
    /// effect doesn’t invoke itself repeatedly; it gets only one opportunity to affect an event or
    /// any modified events that may replace that event." Two of them make three choices. The
    /// Valeyard.
    ///
    /// [CR 614.5]: https://yawgatog.com/resources/magic-rules/#R6145
    /// [CR 701.55c]: https://yawgatog.com/resources/magic-rules/#R70155c
    pub const fn faces_villainous_choice_again(players: Players) -> Replacement {
        Replacement {
            replaces: Replaced::VillainousChoice(players),
            rewrite: Rewrite::AdditionalVillainousChoice,
        }
    }

    /// This replacement of token creation or coin flips, applied only "the first time you would
    /// create one or more tokens each turn" (Moonlit Meditation) or "the first time you flip one
    /// or more coins each turn" (Edgar, King of Figaro). Any other replacement is unchanged.
    #[must_use]
    pub const fn first_each_turn(self) -> Replacement {
        let replaces = if let Replaced::Tokens { players, of, .. } = self.replaces {
            Replaced::Tokens {
                players,
                first_each_turn: true,
                of,
            }
        } else if let Replaced::CoinFlips { players, .. } = self.replaces {
            Replaced::CoinFlips {
                players,
                first_each_turn: true,
            }
        } else {
            return self;
        };
        Replacement {
            replaces,
            rewrite: self.rewrite,
        }
    }
}
