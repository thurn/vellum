//! The full rules of the variants of [`Condition`](super::Condition) about spells cast and what was
//! paid, one section for each variant. The module holds no code: the variants' doc comments link
//! here so that the enum stays short.
//!
//! # `WasCastWith`
//!
//! "If that creature was cast for its warp cost": there is such an object, and each one's own spell
//! was cast with this kind of cost, whoever cast it. It reads of any permanent what
//! [`crate::Condition::Paid`] reads of the ability's own source. A permanent that was not cast, as
//! a token or a copy of a permanent, paid nothing ([CR 707.2]): "Other effects (including
//! type-changing and text-changing effects), status, counters, and stickers are not copied." Full
//! Bore says it of its target.
//!
//! # `Cast`
//!
//! "If you cast it": there is such an object, and every one is a permanent that was a
//! spell its controller cast, which became that permanent as it resolved. A copy of a
//! spell was not cast ([CR 707.10]): "a copy of a spell isn't cast". A permanent that was
//! put onto the battlefield, or that left and came back, is a new object that was not
//! (see [CR 400.7]). An ability whose source has left the battlefield asks what the source
//! was ([CR 608.2h]): "the effect uses the object's last known information." Kept only in a
//! game with a card that asks (`vellum_kernel`'s `Memo::Cast`).
//!
//! # `SpentMana`
//!
//! "If {R}{R} was spent to cast it": at least each colored or colorless mana symbol in
//! `ManaCost`, and at least its total mana, was spent to cast this spell or the spell that
//! became this permanent. Vibrance checks `{R}{R}` and `{G}{G}` on its enters triggers (both
//! at trigger time and on resolution, [CR 603.4]). A copy of a spell was not cast and
//! fails the check ([CR 707.10]). Kept only in a game with a card that reads it
//! (`vellum_kernel`'s `Capability::ManaSpent`).
//!
//! # `ActivationSpentFrom`
//!
//! "If mana from a [subtype] was spent to activate this ability", of the activated ability that
//! asks. The permanent is judged as it makes the mana ([CR 106.3]): "If mana is produced by an
//! ability, the source of that mana is the source of that ability". So a Treasure sacrificed
//! for the mana counts. A copy of the ability was put on the stack and not activated, so the
//! condition fails for it. Only an ability with no X asks it, because the ability's stack
//! entry keeps the answer where it would keep X. Jetmir's Fixer.
//!
//! # `ActivationCostHasX`
//!
//! "If that spell's mana cost or that ability's activation cost contains {X}", the intervening
//! "if" of an ability that triggers on a spell being cast or an ability being activated: an
//! {X} symbol is in the spell's mana cost, or in the ability's activation cost
//! ([CR 602.2b]): "An activated ability's analog to a spell's mana cost (as referenced in rule
//! 601.2f) is its activation cost." X announced as 0 is still an {X}. "−X" and "Pay X life"
//! have no {X} symbol, and an additional cost is no part of a mana cost. The cost does not
//! change, so the ability need not ask again as it resolves
//! ([`crate::Condition::settled_by_event`]). Unbound Flourishing.
//!
//! # `ActivationCostHasTap`
//!
//! "Whenever a player activates an ability ... with {T} in its activation cost", the
//! intervening "if" of an ability that triggers on an ability being activated: the {T}
//! symbol is in that ability's activation cost ([CR 107.5]): "The tap symbol is {T}." A
//! cost that taps other permanents, or has {Q}, has none. The cost does not change, so the
//! ability need not ask again as it resolves ([`crate::Condition::settled_by_event`]). Imprison.
//!
//! # `Sacrificed`
//!
//! "It was sacrificed": the intervening "if" of an ability that triggers on each permanent put
//! into a graveyard from the battlefield, mostly with [`crate::Condition::Not`] for "if it wasn't
//! sacrificed". Any sacrifice counts ([CR 701.21a]): "To sacrifice a permanent, its controller
//! moves it from the battlefield directly to its owner's graveyard." So does one that paid a
//! cost or that an opponent caused. A permanent that was destroyed, or that a state-based action
//! put there, wasn't sacrificed. Nothing later changes the answer, so the ability doesn't ask
//! again as it resolves ([`crate::Condition::settled_by_event`]). Urza's Miter.
//!
//! [CR 701.21a]: https://yawgatog.com/resources/magic-rules/#R70121a
//!
//! # `AnotherPlayerSpentManaToCast`
//!
//! "When you cast that spell, if another player spent mana to cast it", the intervening "if" of an
//! ability that triggers as you cast a spell: another player paid some of its generic mana for
//! assist ([CR 702.132a]): "the player you chose may pay for any amount of the generic mana in the
//! spell's total cost." The trigger then records that player instead of the caster, and the effect
//! names them as [`crate::Players::ThatPlayer`]. Who paid does not change, so the ability need not
//! ask again as it resolves ([`crate::Condition::settled_by_event`]), and a spell that was countered
//! first makes no difference. Yume, Chronicler of Valor.
//!
//! # `CastSpellThisTurn`
//!
//! "If you've cast a spell with mana value 4 or greater this turn" (Rhino, Barreling
//! Brute): at least one of the named players cast a spell this turn that the filter
//! accepted as it became cast, whatever happened to the spell afterwards. A spell's mana
//! value then includes the value chosen for X ([CR 202.3e]). The filter is read for the
//! player who cast the spell and as the card prints it, without the asking object's
//! text changes.
//!
//! # `CastAnotherOfThisName`
//!
//! "If you've cast another spell named [this spell's name] this game", asked by a spell as it
//! resolves: its controller cast a spell with that name at any time this game, other than this
//! one, whatever became of it ([CR 601.2i]): "then the spell becomes cast." A copy that was not
//! cast never counts ([CR 707.10]): "a copy of a spell isn't cast".
//!
//! # `CastAnother`
//!
//! "If you've cast another [filter] spell this turn": the controller cast a spell that the
//! filter accepted as it became cast ([CR 601.2i]), before or after this object and whatever
//! became of it, other than this object itself. A copy of a spell never counts
//! ([CR 707.10]). An object that wasn't cast needs only one such spell, and so does a card
//! that asks before it is cast ([`crate::Face::cast_only_if`]). Asked by a spell, or as a
//! permanent enters or by its own "when this enters". Dream Thief, Talara's Battalion.
//!
//! # `FirstCastThisTurn`
//!
//! "If it's the first instant spell, the first sorcery spell, or the first Otter spell other
//! than Alania you've cast this turn" (Alania, Divergent Storm): the spell that triggered
//! the ability was, for one of `filters`, the first its caster cast this turn that the
//! filter accepted as it became cast ([CR 601.2i]): "the spell becomes cast." With
//! `besides_this`, the spell that became the asking permanent is not counted. It is a fact
//! of the event that cannot change, so the ability says it with
//! [`crate::Ability::triggers_while`].
//!
//! # `AsCast`
//!
//! "If [condition] as you cast this spell": whether the condition held as this spell became
//! cast ([CR 601.2i]): "the spell becomes cast." Its costs were paid by then, and nothing
//! that happens later changes the answer. A copy of the spell was never cast, so it answers
//! no ([CR 707.10]): "a copy of a spell isn't cast". Only a spell's own ability asks it.
//! Steer Clear asks it of "you controlled a Mount".
//!
//! [CR 106.3]: https://yawgatog.com/resources/magic-rules/#R1063
//! [CR 107.5]: https://yawgatog.com/resources/magic-rules/#R1075
//! [CR 202.3e]: https://yawgatog.com/resources/magic-rules/#R2023e
//! [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
//! [CR 601.2i]: https://yawgatog.com/resources/magic-rules/#R6012i
//! [CR 602.2b]: https://yawgatog.com/resources/magic-rules/#R6022b
//! [CR 603.4]: https://yawgatog.com/resources/magic-rules/#R6034
//! [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
//! [CR 702.132a]: https://yawgatog.com/resources/magic-rules/#R702132a
//! [CR 707.2]: https://yawgatog.com/resources/magic-rules/#R7072
//! [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
