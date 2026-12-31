//! The events a replacement effect can replace.

use crate::CounterKind;
use crate::DamageMatch;
use crate::Draws;
use crate::Filter;
use crate::Objects;
use crate::Players;
use crate::Subtype;
use crate::Types;
use crate::Zone;

/// The event a replacement effect replaces.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Replaced {
    /// "You" learning ([CR 701.48a](https://yawgatog.com/resources/magic-rules/#R70148a)),
    /// "you" being the owner of the card with the ability, which works in a graveyard.
    Learn,
    /// No event.
    None,
    /// The permanent with the ability entering the battlefield
    /// ([CR 614.1c](https://yawgatog.com/resources/magic-rules/#R6141c)): "Effects that read
    /// '[This permanent] enters with . . . ,' 'As [this permanent] enters . . . ,' or '[This
    /// permanent] enters as . . . ' are replacement effects."
    /// ([CR 614.12](https://yawgatog.com/resources/magic-rules/#R61412)): "Some replacement
    /// effects modify how a permanent enters the battlefield. ... Such effects may come from
    /// the permanent itself if they affect only that permanent".
    ThisEnters,
    /// A card drawn by these players, "you" being the permanent's controller
    /// ([CR 614.1a](https://yawgatog.com/resources/magic-rules/#R6141a)): "Effects that use the
    /// word 'instead' are replacement effects." It applies even to a draw from an empty
    /// library ([CR 121.6a](https://yawgatog.com/resources/magic-rules/#R1216a)): "An effect
    /// that replaces a card draw is applied even if no cards could be drawn because there are
    /// no cards in the affected player's library." Which of their draws it replaces is
    /// [`Draws`].
    Draw(Players, Draws),
    /// An object the filter accepts, read for the permanent's controller, being put into a
    /// zone from any zone.
    PutInto(&'static Filter, Zone),
    /// [`Replaced::PutInto`], but not of a card discarded to pay for its own cycling ability:
    /// "and it wasn't cycled" ([`Replacement::put_into_not_cycled`]).
    PutIntoNotCycled(&'static Filter, Zone),
    /// A permanent the filter accepts, read for the controller of the one with the ability,
    /// dying ([CR 700.4](https://yawgatog.com/resources/magic-rules/#R7004)): "The term dies
    /// means “is put into a graveyard from the battlefield.”"
    Dies(&'static Filter),
    /// [`Replaced::Dies`] of any permanent the filter accepts but the one with the ability: "If
    /// another creature would die". Where that one dies together with others, the others are
    /// replaced and it dies. Void Maw.
    OtherDies(&'static Filter),
    /// An object the filter accepts entering the battlefield from any zone, other than the
    /// permanent with the ability. The filter is read for the permanent's controller and asked
    /// of the object as it would exist on the battlefield
    /// ([CR 614.12](https://yawgatog.com/resources/magic-rules/#R61412)): "To determine which
    /// replacement effects apply and how they apply, check the characteristics of the
    /// permanent as it would exist on the battlefield". With `not_cast`, only an object that
    /// is not the permanent a resolving spell becomes ("and it wasn't cast").
    Enters {
        objects: &'static Filter,
        not_cast: bool,
    },
    /// An object the filter accepts entering the battlefield from any zone, other than the
    /// permanent with the ability, that wasn't cast from its controller's hand (CR 614.12).
    EntersNotCastFromHand(&'static Filter),
    /// "A matching permanent that was played enters": cast as a spell, or played as a land (see
    /// [CR 614.12]). A token created by an effect, a card an effect puts onto the battlefield and
    /// the token a copy of a spell becomes were not played. The filter reads the player who played
    /// it as its controller. Only [`Rewrite::EntersTapped`] applies. Uphill Battle.
    ///
    /// [CR 614.12]: https://yawgatog.com/resources/magic-rules/#R61412
    EntersPlayed(&'static Filter),
    /// An object the filter accepts entering from exile or after being cast from exile
    /// ([`Replacement::shuffled_entering_from_exile`]), read as [`Replaced::Enters`] says.
    EntersFromExile(&'static Filter),
    /// One of these players putting an object the filter accepts onto the battlefield: the player who
    /// plays it, or whom an effect tells to put it there, whoever controls it afterwards
    /// ([`Replacement::entering_costs_sacrifice`]). The players are read as the battlefield is before
    /// it enters, so the object itself is never counted.
    EntersFor {
        objects: &'static Filter,
        players: Players,
    },
    /// The controller of this permanent beginning their turn.
    BeginTurn,
    /// "If you would begin your [draw] step": the controller of this permanent beginning this step of
    /// their turn, each time ([CR 614.10](https://yawgatog.com/resources/magic-rules/#R61410)):
    /// "Once a step, phase, or turn has started, it can no longer be skipped". The engine asks of
    /// the draw step alone. A player who skips the draw step of their first turn does not begin it
    /// ([`Replacement::may_skip_draw_step`]).
    BeginStep(crate::TurnStep),
    /// One of these players beginning an extra turn ([`Replacement::skips_extra_turns`]).
    BeginExtraTurn(Players),
    /// Damage a source would deal to a permanent or a player, of the sources, recipients and
    /// kind of damage the [`DamageMatch`] accepts
    /// ([CR 614.1a](https://yawgatog.com/resources/magic-rules/#R6141a)): "Effects that use
    /// the word 'instead' are replacement effects." With [`Rewrite::Multiply`], "it deals
    /// double (triple) that damage instead" (Furnace of Rath, Fiery Emancipation); with
    /// [`Rewrite::Plus`], "it deals that much damage plus N instead" (Torbran, Thane of Red
    /// Fell). With [`Rewrite::PreventAll`], [`Rewrite::Prevent`], [`Rewrite::PreventAndMill`] and
    /// [`Rewrite::PreventAndBothDrawHalf`], a prevention effect.
    Damage(&'static DamageMatch),
    /// Damage any source would deal to these players, "you" being the permanent's controller.
    /// With [`Rewrite::PreventAll`], a prevention effect
    /// ([CR 615.1a](https://yawgatog.com/resources/magic-rules/#R6151a)): "Effects that use
    /// the word “prevent” are prevention effects."
    DamageTo(Players),
    /// Damage any source would deal to the permanent with the ability: "If damage would be
    /// dealt to [this permanent]", with [`Rewrite::PreventAndAddCounters`]
    /// ([`Replacement::prevents_damage_for_counters`]).
    /// With [`Rewrite::PreventAndTrigger`], a reflexive ability triggers for it instead
    /// ([`Replacement::prevents_damage_then`]).
    /// With [`Rewrite::DealAndClearPriorDamage`], the damage is dealt and the damage marked before
    /// it is removed ([`Replacement::DAMAGE_HEALS_PRIOR`]).
    DamageToThis,
    /// Noncombat damage to the permanent with the ability. Counters are put only for damage
    /// this ability actually prevents ([`Replacement::prevents_noncombat_damage_for_counters`]).
    NoncombatDamageToThis,
    /// The removal, because of damage, of all loyalty counters on a planeswalker the filter
    /// accepts ([`Replacement::leave_one_loyalty`]).
    AllLoyaltyFromDamage(&'static Filter),
    /// One or more tokens an effect would create under the control of `players`, "you" being
    /// the permanent's controller
    /// ([CR 614.1a](https://yawgatog.com/resources/magic-rules/#R6141a)): "Effects that use the
    /// word 'instead' are replacement effects."
    Tokens {
        players: Players,
        /// "The first time you would create one or more tokens each turn"
        /// ([`Replacement::first_each_turn`]).
        first_each_turn: bool,
        /// "One or more creature tokens": only tokens with one of these types, of any type with
        /// `None` ([`Replacement::multiplies_tokens_of`]).
        of: Option<Types>,
    },
    /// [`Replaced::Tokens`] of a subtype ([`Replacement::plus_token_to_subtype`]).
    TokensOfSubtype { players: Players, subtype: Subtype },
    /// One or more counters of `kind` (of any kind with `None`) being put on a permanent the
    /// filter accepts, read for the permanent with the ability's controller. With
    /// `only_effects`, only counters an effect puts: not those of a cost (a loyalty ability's)
    /// or of a turn-based action (a Saga's lore counter as its controller's precombat main phase
    /// begins) ([CR 614.1a](https://yawgatog.com/resources/magic-rules/#R6141a)): "Effects that
    /// use the word 'instead' are replacement effects."
    Counters {
        objects: &'static Filter,
        kind: Option<CounterKind>,
        only_effects: bool,
        /// Who must be putting the counters, or `None` for anyone: "If you would put one or
        /// more counters on ...". An object that enters with counters has them put by the
        /// effect's chosen player, else by its controller
        /// ([CR 122.6a](https://yawgatog.com/resources/magic-rules/#R1226a)): "If the effect
        /// doesn't specify a player, the object's controller puts those counters on it."
        by: Option<Players>,
        /// The players whose counters are replaced too, or `None` where only permanents
        /// are: "on a permanent or player".
        players: Option<Players>,
    },
    /// An instruction for these players to draw one or more cards, before its individual
    /// draws (see CR 121.2a).
    DrawOfAny(Players),
    /// One of these players milling one or more cards ([`Replacement::mills_plus`],
    /// [`Replacement::multiplies_milling`]), "you"
    /// being the permanent's controller.
    Mill(Players),
    /// One of these players gaining life ([`Replacement::multiplies_life_gained`],
    /// [`Replacement::plus_life_gained`]), "you" being the permanent's controller.
    GainLife(Players),
    /// A spell or ability causing the player who controls it to gain life
    /// ([`Replacement::LOSE_INSTEAD_OF_OWN_GAIN`]), whoever that is. The lifelink of damage that a
    /// spell or ability deals is caused by it too, and that of combat damage by none
    /// (see CR 702.15b).
    GainLifeByOwnSpellOrAbility,
    /// One of these players losing life, to an effect, to damage or by paying it
    /// ([`Replacement::multiplies_life_lost`]), "you" being the permanent's controller.
    LoseLife(Players),
    /// Life the affected player would lose from radiation
    /// ([`Replacement::GAINS_LIFE_FROM_RADIATION`]), that player being the permanent's controller
    /// ([CR 729.1a](https://yawgatog.com/resources/magic-rules/#R7291a)): "A card that refers to
    /// life loss “from radiation” refers to life lost as a result of the triggered ability
    /// associated with rad counters." Any other loss is left alone.
    RadiationLoss,
    /// "If [player] would lose the game". Conceding and another player winning bypass this event.
    LosingGame(Players),
    /// "If your life total would be reduced to 0 or less" (see CR 119.3).
    LifeReducedToZeroOrLess,
    /// One of these players flipping one or more coins at the bidding of one instruction
    /// ([`Replacement::wins_flips`], [`Replacement::flips_two_ignoring_one`]), "you" being the permanent's controller.
    CoinFlips {
        players: Players,
        /// "The first time you flip one or more coins each turn"
        /// ([`Replacement::first_each_turn`]).
        first_each_turn: bool,
    },
    /// A permanent the filter accepts exploring, read for the controller of the one with the
    /// ability ([`Replacement::scries_before_exploring`]).
    Explore(&'static Filter),
    /// A permanent the filter accepts conniving, read for the controller of the one with the
    /// ability ([`Replacement::draws_before_conniving`]).
    Connive(&'static Filter),
    /// One of these players proliferating ([`Replacement::multiplies_proliferating`]), "you"
    /// being the permanent's controller.
    Proliferate(Players),
    /// One of these players surveiling, "you" being the permanent's controller
    /// ([`Replacement::surveils_more`]).
    Surveil(Players),
    /// "You" planeswalking, "you" being the permanent's controller (CR 701.31a).
    Planeswalk,
    /// One of these players scrying one or more cards ([`Replacement::scries_plus`]), "you" being
    /// the permanent's controller.
    Scry(Players),
    /// The card the ability is on being discarded, from its owner's hand: madness's first
    /// ability ([CR 702.35a](https://yawgatog.com/resources/magic-rules/#R70235a)): "If a
    /// player would discard this card, that player discards it, but exiles it instead of
    /// putting it into their graveyard", as Fiery Temper and Anje's Ravager's cards say.
    Discarded,
    /// The card the ability is on being discarded, from its owner's hand, because of a spell or
    /// ability an opponent of its owner controls ([`crate::Ability::discarded_onto_battlefield`]):
    /// "If a spell or ability an opponent controls causes you to discard this card", as
    /// Dodecapod and Obstinate Baloth say. A cost its owner pays to cast a spell or activate an
    /// ability of their own is no such cause.
    DiscardedByOpponent,
    /// An opponent's spell or ability causes this permanent's controller to discard a card
    /// ([`Replacement::DISCARDED_TO_LIBRARY_TOP`]).
    ControllerDiscardsByOpponent,
    /// An effect, whoever controls it, causes this permanent's controller to discard a card
    /// ([`Replacement::EFFECT_DISCARD_TO_LIBRARY_TOP`]).
    ControllerDiscardsByEffect,
    /// The object with the ability being put into this zone from any zone: "If [this card]
    /// would be put into a graveyard from anywhere" ([`Replacement::this_shuffled_instead`]).
    /// It applies to that object only, in each zone its ability works in
    /// ([`crate::Ability::zones`]), and a copy of it applies to the copy alone.
    ThisPutInto(Zone),
    /// The object with the ability entering the battlefield when it wasn't cast, or no mana was
    /// spent to cast it: "If this creature would enter and it wasn't cast or no mana was spent to
    /// cast it" ([`Replacement::this_instead_if_unpaid`]). It applies to that object only, as
    /// the permanent it would be, a copy it enters as included.
    ThisEntersUnpaid,
    /// The permanent with the ability dying: "If this creature would die, exile it instead"
    /// ([`Replacement::this_dies_to`], see [CR 614.1a]). Milling or discarding it is not replaced
    /// ([CR 700.4]: "The term dies means 'is put into a graveyard from the battlefield.'").
    ///
    /// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
    /// [CR 700.4]: https://yawgatog.com/resources/magic-rules/#R7004
    ThisDies,
    /// The permanent with the ability leaving the battlefield for any zone
    /// ([`Replacement::THIS_LEAVES_EXILED`]). The rules read it of a permanent that is granted it.
    ThisLeaves,
    /// A permanent these name being destroyed ([`Replacement::if_destroyed`]).
    Destroyed(Objects),
    /// Another permanent the filter accepts being destroyed
    /// ([`Replacement::if_another_destroyed`]).
    DestroyedMatching(&'static Filter),
    /// Objects entering, the next time some do ([`Replacement::next_enter_with_counters`]).
    NextEnter(&'static Filter),
    /// "As this creature transforms into [name]" ([CR 701.27i]): this permanent transforms and the
    /// face turned up is the one that has the ability, which applies "while that permanent is
    /// transforming", so nothing uses the stack. A permanent that enters with the face up does not
    /// transform. Sephiroth, One-Winged Angel's and Shinryu, Transcendent Rival's.
    ///
    /// [CR 701.27i]: https://yawgatog.com/resources/magic-rules/#R70127i
    ThisTransforms,
    /// "As this Equipment becomes attached to a creature": this permanent becomes attached to one
    /// that the filter accepts ([CR 701.3a]), by an effect or as it enters. It is done as part of
    /// attaching it, so nothing uses the stack and it comes before any ability triggers on the
    /// attaching. The rules list no such wording, so it works as "As [this permanent] enters" does
    /// (see [CR 614.1c]). An effect that would attach it to what it is already on does nothing (see
    /// CR 701.3b). [`Replacement::choose_as_attached`], [`Replacement::choose_value_as_attached`].
    /// Dinosaur Headdress and Psychic Paper.
    ///
    /// [CR 614.1c]: https://yawgatog.com/resources/magic-rules/#R6141c
    /// [CR 701.3a]: https://yawgatog.com/resources/magic-rules/#R7013a
    ThisAttaches(&'static Filter),
    /// "As this creature is turned face up" ([`Replacement::turned_face_up_with_counters`]).
    ThisTurnedFaceUp,
    /// The permanent with the ability untapping during its controller's untap step, and at no
    /// other time or by an effect ([`Replacement::untaps_by_removing`]).
    ThisUntapsInUntapStep,
    /// A permanent the filter accepts, whoever controls it, untapping during its controller's untap
    /// step ([`Replacement::loses_counters_instead_of_untapping`]).
    UntapsInUntapStep(&'static Filter),
    /// `players` rolling one or more dice ([`Replacement::roll_die_advantage`], CR 706.6).
    RollDie(Players),
    /// One of these players facing a villainous choice
    /// ([`Replacement::faces_villainous_choice_again`]), "you" being the permanent's controller.
    VillainousChoice(Players),
    /// One of these players copying a spell one or more times
    /// ([`Replacement::copies_spell_again`]), "you" being the permanent's controller.
    CopySpell(Players),
    /// One or more tokens with any of these subtypes that would be created under the control of
    /// the permanent's controller ([`Replacement::tokens_become_one_of_each`]).
    TokensOfSubtypes(&'static [Subtype]),
    /// One or more +1/+1 counters that a modular triggered ability would put on a permanent the
    /// filter accepts ([`Replacement::plus_modular_counters`]).
    ModularCounters(&'static Filter),
    /// A spell being countered by a spell or ability that the permanent's controller controls
    /// ([`Replacement::COUNTERED_TO_EXILE`]). A spell that can't be countered would not be, so
    /// nothing replaces it.
    CounteredByYou,
    /// One of these players searching a library ([`Replacement::searches_top`]).
    SearchLibrary(Players),
}
