//! [`Condition`], the vocabulary of what may be true or false of the game.

use crate::Colors;
use crate::CounterKind;
use crate::cost::CastingKind;
use crate::effect::{Amount, Objects, Players};
use crate::filter::Filter;
use crate::index::GrantIx;
use crate::mana::ManaCost;

use super::{Comparison, TurnPoint};

/// Something true or false of the game: the "if" of an [`crate::Effect::If`], or the intervening
/// "if" of a triggered ability ([CR 603.4]): "When the trigger event occurs, the ability checks
/// whether the stated condition is true. The ability triggers only if it is; otherwise it does
/// nothing. If the ability triggers, it checks the stated condition again as it resolves."
///
/// [CR 603.4]: https://yawgatog.com/resources/magic-rules/#R6034
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Condition {
    /// "If you do", "if they do", "if a card was discarded this way": the instruction before
    /// did what it says (the [module](crate::effect) says which instruction that is).
    Did,
    /// [`Condition::Did`] of a reflexive ability that triggers once for each counter the
    /// instruction before put ([CR 603.12a]): "if the trigger event or events occur multiple times
    /// during the resolution of the spell or ability that created it, the reflexive triggered
    /// ability will trigger once for each of those times." Etched Slith's "Put a +1/+1 counter on
    /// it. When you do" triggers twice where a replacement effect puts two counters, as its ruling
    /// says. Anywhere else it is `Did`.
    ///
    /// [CR 603.12a]: https://yawgatog.com/resources/magic-rules/#R60312a
    DidEach,
    /// "If [a permanent of these] shares a color with the mana that land produced": one of them
    /// has a color among the mana that the tap for mana the ability triggered on made
    /// ([`crate::TriggerEvent::TappedForMana`]). Colorless mana has no color ([CR 105.2c]): "A
    /// colorless object has no color." Read as the ability resolves, so of the object's colors
    /// then. C.A.M.P.
    ///
    /// [CR 105.2c]: https://yawgatog.com/resources/magic-rules/#R1052c
    SharesProducedColor(Objects),
    /// "If a player is dealt damage this way": some instruction of this resolution, this one
    /// or an earlier one, dealt damage to a player, where [`Condition::Did`] reads only the
    /// instruction before. Damage to a creature or planeswalker does not count, and damage
    /// that was prevented was never dealt ([CR 615.6]): "If damage that would be dealt is
    /// prevented, it never happens." Sonic Shrieker deals damage, gains life, then asks.
    ///
    /// [CR 615.6]: https://yawgatog.com/resources/magic-rules/#R6156
    DealtDamageToPlayer,
    /// "When its power becomes 20 this way": the last instruction of this resolution to modify
    /// [`Objects::This`] left its power at exactly this number, and it was another before.
    /// Inferno of the Star Mounts.
    PowerBecameThisWay(u8),
    /// "Unless it was unattached from a Ninja" (Shuriken): whether the permanent that the cost
    /// of this activated ability unattached an Equipment from passed the filter as that cost was
    /// paid, whatever it has become since ([CR 602.2b]): "The remainder of the process for
    /// activating an ability is identical to the process for casting a spell listed in rules
    /// 601.2b-i." Those costs are paid then. The answer is kept on the ability's stack entry as
    /// its X, so only an activated ability whose cost unattaches, and that puts no other number
    /// there, asks it.
    ///
    /// [CR 602.2b]: https://yawgatog.com/resources/magic-rules/#R6022b
    UnattachedFrom(&'static Filter),
    /// "The land returned to pay this cost had a nonbasic subtype immediately before leaving"
    /// (Wonderscape Sage): the one land that the cost of this activated ability returned to its
    /// owner's hand had a land type other than the five basic ones ([CR 205.3i]) as it last
    /// existed on the battlefield (see CR 608.2h). A basic land that an effect gave such a type
    /// had one, and a nonbasic land with no subtypes had none.
    ///
    /// [CR 205.3i]: https://yawgatog.com/resources/magic-rules/#R2053i
    ReturnedLandHadNonbasicType,
    /// "If it was kicked", "if its evoke cost was paid": the spell was cast with this kind of
    /// alternative or additional cost, or the permanent's spell was ([CR 702.33d]): "If a spell's
    /// controller declares the intention to pay any of that spell's kicker costs, that spell has
    /// been 'kicked.'"
    ///
    /// [CR 702.33d]: https://yawgatog.com/resources/magic-rules/#R70233d
    Paid(CastingKind),
    /// "If that creature was cast for its warp cost." [Rules](super::casting_docs#wascastwith).
    WasCastWith(Objects, CastingKind),
    /// One amount against another: "if you control three or more artifacts", "if it has a
    /// time counter on it".
    Compare(Amount, Comparison, Amount),
    /// "If it's a [filter]": there is such an object and every one passes the filter, read
    /// for the ability's controller.
    Is(Objects, Filter),
    /// "If it's a creature card", asked of a permanent that may be face down: there is such an
    /// object, and the card that represents every one passes the filter, as it would be face up and before
    /// any effect changes it. [`Condition::Is`] reads a face-down permanent as the 2/2 it is (see
    /// [CR 708.2]). A double-faced card has only its front
    /// face's characteristics ([CR 712.6a]). A token is no card, so of one it never holds.
    /// Hauntwoods Shrieker asks it of the permanent it reveals.
    ///
    /// [CR 708.2]: https://yawgatog.com/resources/magic-rules/#R7082
    /// [CR 712.6a]: https://yawgatog.com/resources/magic-rules/#R7126a
    CardIs(Objects, Filter),
    /// "If it entered this turn", "as long as this entered this turn": there is such an
    /// object, and every one is a permanent that entered the battlefield this turn.
    EnteredThisTurn(Objects),
    /// "If it's the first time counters have been put on that creature this turn" (Stalwart
    /// Successor), the intervening "if" of a counters-put trigger
    /// ([`crate::TriggerEvent::CountersPut`]) about the permanent the counters were put on: no
    /// counters of any kind were put on it earlier in the turn. Counters it was given as it
    /// entered count ([CR 122.6]): "putting counters on that object while it's on the
    /// battlefield and also to an object that's given counters as it enters the battlefield."
    /// Counters of two kinds put at once are one time. What the event was does not change, so the
    /// ability need not ask again as it resolves ([`Condition::settled_by_event`]).
    ///
    /// [CR 122.6]: https://yawgatog.com/resources/magic-rules/#R1226
    FirstCountersThisTurn(Objects),
    /// "If it's the first time +1/+1 counters have been put on that permanent this turn":
    /// [`Condition::FirstCountersThisTurn`] of counters of this kind alone, so that counters of
    /// another kind put on it before change nothing. The engine keeps it of +1/+1 counters only.
    /// Botanical Brawler.
    FirstCountersOfKindThisTurn(Objects, CounterKind),
    /// "If a counter was put on this creature this turn" (Wakka, Devoted Guardian): counters of
    /// any kind were put on the object this turn, by any player, whatever became of them since.
    /// Counters it entered with count, and so do counters moved onto it (see CR 122.6). An object
    /// that left and returned is a new one, on which none were put (see CR 400.7). It is only the
    /// whole condition of an ability, about [`Objects::This`]. Nothing later in the turn makes it
    /// false, so a trigger that asks doesn't ask again as it resolves, when its source may have left
    /// ([`Condition::settled_by_event`]).
    ReceivedCounterThisTurn(Objects),
    /// "If it's the first time that creature has become tapped this turn" (Captain America, Living
    /// Legend), the whole intervening "if" of a "becomes tapped" trigger
    /// ([`crate::TriggerEvent::BecomesTapped`]) about the permanent that became tapped: it did not
    /// become tapped earlier in the turn, whoever controlled it then. One that entered tapped did
    /// not become tapped. What the event was does not change ([`Condition::settled_by_event`]).
    FirstTimeTappedThisTurn(Objects),
    /// "You put a lore counter on this Saga this turn": one of these players put a counter of this
    /// kind on the object this turn, or its controller was given it as it entered (see CR 122.6a).
    /// It is the condition of a permission to play the card its Saga exiled
    /// ([`crate::CastTerms::only_if`]), "During any turn you put a lore counter on this Saga, you
    /// may play that card", and [`Objects::This`] is the Saga: the card remembers who has put
    /// counters on it, after the Saga has left too. The engine keeps it of lore counters alone.
    PutCounterThisTurn(Players, Objects, CounterKind),
    /// "If it's on the battlefield": there is such an object, on the battlefield. Of the ability's
    /// source, it is still the object that it was when the ability triggered: one that left and
    /// came back is a new object ([CR 400.7](https://yawgatog.com/resources/magic-rules/#R4007)).
    OnBattlefield(Objects),
    /// Whether this permanent's current power exceeds every other creature's power.
    StrictlyGreatestPower(Objects),
    /// "If it's a token", and with [`Condition::Not`], "if it isn't a token": there is such an
    /// object, and every one is a token ([CR 111.1]): "Some effects put tokens onto the
    /// battlefield." Of the permanent whose leaving the battlefield triggered the ability, as it
    /// last was there ([CR 603.10a]): "Some zone-change triggers look back in time."
    ///
    /// [CR 111.1]: https://yawgatog.com/resources/magic-rules/#R1111
    /// [CR 603.10a]: https://yawgatog.com/resources/magic-rules/#R60310a
    Token(Objects),
    /// "If you win the flip", and with [`Condition::Not`], "if you lose the flip": the instruction
    /// before was a coin flip ([`crate::Effect::FlipCoin`]) and the player won it ([CR 705.2]): "If
    /// the call matches the result, the player wins the flip. Otherwise, the player loses the
    /// flip."
    ///
    /// [CR 705.2]: https://yawgatog.com/resources/magic-rules/#R7052
    WonFlip,
    /// "If [player] has drawn the first card of their draw step this turn": there is such a player,
    /// and every one has drawn a card in their own draw step this turn. It tells the first card a
    /// player draws in their draw step ([CR 504.1]): "First, the active player draws a card." from
    /// every later one. Kept only in a game with a card that reads it (`vellum_kernel`'s `Count`).
    ///
    /// [CR 504.1]: https://yawgatog.com/resources/magic-rules/#R5041
    DrewInDrawStep(Players),
    /// "If [player] has done all four this turn", of the four ways of bending
    /// ([`crate::Acts::BENDS`]): there is such a player, and every one has waterbent, earthbent,
    /// firebent and airbent this turn, whatever was on the battlefield as they did. Avatar Aang's.
    BentAll(Players),
    /// "A permanent entered the battlefield face down under your control this turn or you
    /// turned a permanent face up this turn": one of the two happened for at least one of
    /// `players`. A manifested or cloaked permanent counts, and so does a face-down spell that
    /// resolved ([CR 708.3]). A player turns a permanent face up by the special action
    /// ([CR 116.2b]) or by an effect they control. It holds for the rest of the turn, whatever
    /// became of the permanent. Kept only in a game with a card that reads it (`vellum_kernel`'s
    /// `Count::FaceDownPlays`). Oblivious Bookworm's.
    ///
    /// [CR 116.2b]: https://yawgatog.com/resources/magic-rules/#R1162b
    /// [CR 708.3]: https://yawgatog.com/resources/magic-rules/#R7083
    FaceDownPlay(Players),
    /// "If it's your turn", "if it's [player]'s turn": the active player ([CR 102.1]: "The
    /// active player is the player whose turn it is.") is one of `players`.
    ///
    /// [CR 102.1]: https://yawgatog.com/resources/magic-rules/#R1021
    TurnOf(Players),
    /// "During extra turns", "if it's an extra turn": an effect gave the active player this turn,
    /// whoever they are and whatever gave it ([CR 500.7]): "Some effects can give a player extra
    /// turns. They do this by adding the turns directly after the specified turn." Medomai the
    /// Ageless.
    ///
    /// [CR 500.7]: https://yawgatog.com/resources/magic-rules/#R5007
    IsExtraTurn,
    /// "If you've been attacked this step." [Rules](super::combat_docs#beenattackedthisstep).
    BeenAttackedThisStep(Players),
    /// One of these players attacked the other this turn.
    /// [Rules](super::combat_docs#attackedplayerthisturn).
    AttackedPlayerThisTurn {
        attacker: Players,
        defender: Players,
    },
    /// The same, with such a creature. [Rules](super::combat_docs#attackedplayerthisturnwith).
    AttackedPlayerThisTurnWith {
        attacker: Players,
        filter: &'static Filter,
        defender: Players,
    },
    /// "If a player attacked you during their last turn."
    /// [Rules](super::combat_docs#attackedyoulastturn).
    AttackedYouLastTurn(Players),
    /// They attacked you this combat. [Rules](super::combat_docs#attackedyouthiscombat).
    AttackedYouThisCombat(Players),
    /// "If that opponent has more life than another of your opponents": one of these players has more
    /// life (see CR 119.1) than some opponent of the ability's controller. Never true in a game with
    /// one opponent, who has no other to be ahead of. Breena, the Demagogue.
    HigherLifeThanAnotherOpponent(Players),
    /// "If no opponent has more life than that player", of an ability that triggers as a creature
    /// attacks a player: no opponent of the ability's controller has more life (see CR 119.1) than
    /// the attacked player, so a tie for the most counts. An intervening "if" clause, checked as
    /// the ability triggers and again as it resolves (see CR 603.4). Guild Artisan.
    DefenderAtMaxOpponentLife,
    /// "During your upkeep", "during combat", "during your turn, before attackers are
    /// declared": whose turn it is (`None`: anyone's), and where in it the game is
    /// ([CR 500.1]): "A turn consists of five phases, in this order: beginning, precombat
    /// main, combat, postcombat main, and ending." Augur il-Vec and Alaborn Veteran restrict
    /// when an ability may be activated with it.
    ///
    /// [CR 500.1]: https://yawgatog.com/resources/magic-rules/#R5001
    During {
        turn: Option<Players>,
        point: TurnPoint,
    },
    /// "If it's the first combat phase of the turn" ([`TurnStep::BeginningOfCombat`]) or "if
    /// it's the first end step of the turn" ([`TurnStep::End`]): the current phase or step is
    /// of that kind, and none came before it this turn. An effect can add either ([CR 500.8],
    /// [CR 500.9]). No other step is accepted. Genji Glove and Y'shtola Rhul.
    ///
    /// [CR 500.8]: https://yawgatog.com/resources/magic-rules/#R5008
    /// [CR 500.9]: https://yawgatog.com/resources/magic-rules/#R5009
    FirstOfTurn(crate::TurnStep),
    /// "If you're the starting player", and with [`Condition::Not`], "if you're not the
    /// starting player": the player who took or takes the game's first turn is one of
    /// `players` ([CR 103.1]): "The player chosen to take the first turn is the starting
    /// player." Gemstone Caverns asks it of its owner's opening hand.
    ///
    /// [CR 103.1]: https://yawgatog.com/resources/magic-rules/#R1031
    StartingPlayer(Players),
    /// "If you're the defending player": there is such a player, and every one of the first is
    /// among the second, as "you" is among [`Players::DefendingPlayer`]. You are the defending
    /// player of a creature that attacks you, a planeswalker you control or a battle you protect
    /// ([CR 508.5]), where [`Filter::AttackingYouOrYourPlaneswalkers`] leaves out the battle. A
    /// trigger keeps the player its creature attacked, so the answer is the same as it resolves.
    /// Kazuul, Tyrant of the Cliffs.
    ///
    /// [CR 508.5]: https://yawgatog.com/resources/magic-rules/#R5085
    IsPlayer(Players, Players),
    /// "If you cast it." [Rules](super::casting_docs#cast).
    Cast(Objects),
    /// "If it was cast", by any player: [`Condition::Cast`], or a player cast the spell and then
    /// lost control of it. The Tarrasque.
    WasCast(Objects),
    /// "If you cast it from your hand": [`Condition::Cast`], and the spell was cast from this
    /// zone ([CR 601.2a]): "a player first moves that card (or that copy of a card) from
    /// where it is to the stack." Read of a spell on the stack too, so a replacement of how the
    /// permanent enters may ask it (Patched Plaything). Kept only in a game with a card that
    /// asks (`vellum_kernel`'s `Memo::CastFrom`).
    ///
    /// [CR 601.2a]: https://yawgatog.com/resources/magic-rules/#R6012a
    CastFrom(Objects, crate::Zone),
    /// "If it entered from your graveyard or you cast it from your graveyard" (Grist, Voracious
    /// Larva), the intervening "if" of a trigger about the permanent that entered
    /// ([`Objects::TriggeredOn`]): you own the card, and it was put onto the battlefield from
    /// this zone, or you cast its spell from there. A token and a card from another player's
    /// graveyard were in no zone of yours. How it entered does not change, so the ability need
    /// not ask again as it resolves ([`Condition::settled_by_event`]). Kept only in a game with a
    /// card that asks (`vellum_kernel`'s `Memo::EnteredFrom` and `Memo::CastFrom`).
    EnteredOrCastFromYour(crate::Zone),
    /// "If it wasn't cast": no player cast the permanent an enters trigger is about, not even one
    /// who then lost control of the spell. It is the whole intervening "if". Preston, the Vanisher.
    EnteredUncast,
    /// "As long as this is monstrous", "if it isn't monstrous" with [`Condition::Not`]: there
    /// is such an object, and every one is a monstrous permanent ([CR 701.37b]): "Once a
    /// permanent becomes monstrous, it stays monstrous until it leaves the battlefield."
    ///
    /// [CR 701.37b]: https://yawgatog.com/resources/magic-rules/#R70137b
    Monstrous(Objects),
    /// "If it's attacking a battle." [Rules](super::combat_docs#attackingbattle).
    AttackingBattle(Objects),
    /// "As long as it's attacking alone." [Rules](super::combat_docs#attackingalone).
    AttackingAlone(Objects),
    /// "If no other creatures are attacking that player."
    /// [Rules](super::combat_docs#attackingthatplayeralone).
    AttackingThatPlayerAlone(Objects),
    /// "If it was attacking or blocking alone." [Rules](super::combat_docs#foughtalone).
    FoughtAlone(Objects),
    /// "If it was sacrificed." [Rules](super::casting_docs#sacrificed).
    Sacrificed(Objects),
    /// "As long as it attacked a battle this turn."
    /// [Rules](super::combat_docs#attackedbattlethisturn).
    AttackedBattleThisTurn(Objects),
    /// An object named here dealt combat damage to a creature this turn (see CR 510.2).
    DealtCombatDamageToCreatureThisTurn(Objects),
    /// This source dealt positive damage to a different creature this turn.
    DamagedAnotherCreatureThisTurn(Objects),
    /// "If you control a creature that fought this turn" (Boxing Ring): an object in this set
    /// fought this turn, whatever made it fight and whoever controlled it then. A creature that
    /// fought dealing no damage still fought ([CR 701.14a]): "Each of those creatures deals damage
    /// equal to its power to the other creature." One that left and returned is a new object, which
    /// has not fought (see CR 400.7), and one that has left is in no set of permanents.
    ///
    /// [CR 701.14a]: https://yawgatog.com/resources/magic-rules/#R70114a
    FoughtThisTurn(Objects),
    /// "If that creature was dealt excess damage this turn" (Zangief, the Red Cyclone): this
    /// incarnation of an object in this set was dealt excess damage this turn, as
    /// [`Condition::DealtExcessDamage`] counts it. As the whole intervening "if" of a trigger on
    /// damage, it is judged once all the damage dealt at the same time is dealt, and it stays true
    /// of a creature that has died since ([`Condition::settled_by_event`]).
    ReceivedExcessThisTurn(Objects),
    /// The objects were declared as attackers or blockers this combat, even if later
    /// removed from combat (see CR 506.4). Entering attacking or blocking does not count.
    AttackedOrBlockedThisCombat(Objects),
    /// "That creature had to attack this combat": as each was declared as an attacker, some
    /// requirement to attack applied to it ([CR 508.1d]): "The active player checks each creature they
    /// control to see whether it's affected by any requirements (effects that say a creature attacks
    /// if able, or that it attacks if some condition is met)." Being goaded is one, and so are "attacks each combat if
    /// able" and "attacks that player this turn if able". A requirement on the player to attack with
    /// some creature is one of no creature. A cost to attack that let the creature stay home doesn't
    /// change that the requirement applied. It is known until the combat phase ends, also of a
    /// creature that has left the battlefield. Firkraag, Cunning Instigator.
    ///
    /// [CR 508.1d]: https://yawgatog.com/resources/magic-rules/#R5081d
    HadToAttackThisCombat(Objects),
    /// The object attacked this combat alongside at least this many other declared attackers.
    /// Those that left combat or the battlefield since still count, and creatures put onto the
    /// battlefield attacking never do (see CR 508.4).
    AttackedAlongside(Objects, u8),
    /// "If you both own and control this and a [filter] named [its partner]": the ability's
    /// controller owns and controls this permanent and a permanent the filter accepts that has
    /// the name of the other card of this card's meld pair
    /// ([`crate::definition::Shape::Meld`]). It is the condition of the ability that melds them
    /// ([CR 701.42a]): "Meld is a keyword action that appears in an ability on one card in a meld
    /// pair."
    ///
    /// [CR 701.42a]: https://yawgatog.com/resources/magic-rules/#R70142a
    MeldPair(Filter),
    /// "If a card with the chosen name was milled this way": at least one of the objects has
    /// the card name an [`crate::Effect::ChooseValue`] earlier in the same resolution chose
    /// ([CR 201.2a](https://yawgatog.com/resources/magic-rules/#R2012a)): "Two or more objects
    /// have the same name if they have at least one name in common". A milled card is found
    /// wherever it went, as long as that zone is public ([CR 701.17c]): "An effect that refers
    /// to a milled card can find that card in the zone it moved to from the library, as long
    /// as that zone is a public zone." With no name chosen, or "another card" chosen, no object
    /// has it.
    ///
    /// [CR 701.17c]: https://yawgatog.com/resources/magic-rules/#R70117c
    HasChosenName(Objects),
    /// "If you're the monarch", "if you have the initiative": there is such a player, and
    /// every one holds the designation ([CR 726.3]): "Only one player can be the monarch at
    /// a time." With no holder in the game, it is false.
    ///
    /// [CR 726.3]: https://yawgatog.com/resources/magic-rules/#R7263
    Holds(Players, crate::PlayerDesignation),
    /// "Whenever you attack the player who has the initiative": a creature you control is
    /// attacking the player who holds the designation ([CR 508.6]): "A player is “attacking
    /// [a player]” if the first player controls a creature that is attacking the second
    /// player." An attack on that player's planeswalker or a battle is none.
    ///
    /// [CR 508.6]: https://yawgatog.com/resources/magic-rules/#R5086
    AttackingDesignation(crate::PlayerDesignation),
    /// "If you've completed a dungeon": there is such a player, and every one has completed
    /// at least one dungeon this game ([CR 309.7]): "A player completes a dungeon as that
    /// dungeon card is removed from the game."
    ///
    /// [CR 309.7]: https://yawgatog.com/resources/magic-rules/#R3097
    CompletedDungeon(Players),
    /// Whether the player has completed the dungeon with this printed name.
    CompletedDungeonNamed(Players, &'static str),
    /// "If {R}{R} was spent to cast it." [Rules](super::casting_docs#spentmana).
    SpentMana(ManaCost),
    /// Mana from such a permanent paid for it. [Rules](super::casting_docs#activationspentfrom).
    ActivationSpentFrom(crate::Subtype),
    /// "If {S} was spent to cast this spell", of the object itself, on the stack or as the permanent
    /// enters: whether [`PaidAmount::SnowManaSpent`] is one or more. Berg Strider.
    SpentSnowMana,
    /// "If {S} of any of that spell's colors was spent to cast it", of the spell that a "whenever you
    /// cast" ability triggered on: whether some mana a snow permanent made, spent on the spell, was of
    /// one of the colors the spell had as its cost was paid. A colorless spell has none. Boreal
    /// Outrider.
    SpentSnowManaOfSpellsColor,
    /// The cost contains {X}. [Rules](super::casting_docs#activationcosthasx).
    ActivationCostHasX,
    /// The activation cost has {T}. [Rules](super::casting_docs#activationcosthastap).
    ActivationCostHasTap,
    /// A player helped to pay for it. [Rules](super::casting_docs#anotherplayerspentmanatocast).
    AnotherPlayerSpentManaToCast,
    /// "If you removed two or more loyalty counters to activate it", the intervening "if" of an
    /// ability that triggers on a loyalty ability being activated: its whole cost, with X as
    /// announced and what is added to it ([CR 606.5]), removed at least this many. The number is
    /// kept as the ability triggers. Way of the Mind Sculptor.
    ///
    /// [CR 606.5]: https://yawgatog.com/resources/magic-rules/#R6065
    RemovedLoyaltyAtLeast(u8),
    /// "If it exploited that creature", in the effect of an ability that triggers as a creature
    /// dies: the death was the sacrifice to the exploit ability of this ability's source
    /// ([CR 702.110b]): "A creature with exploit “exploits a creature” when the controller of the
    /// exploit ability sacrifices a creature as that ability resolves." It is a fact of the one
    /// death, which the trigger carries, so neither another creature's death nor a creature that
    /// another permanent exploited counts. Silumgar Scavenger.
    ///
    /// [CR 702.110b]: https://yawgatog.com/resources/magic-rules/#R702110b
    ExploitedByThis,
    /// "If it wasn't put onto the battlefield with this ability" (with [`Condition::Not`]): the
    /// permanent whose entering triggered this ability was put onto the battlefield by this
    /// particular ability of this source, not by another permanent with the same ability or any
    /// other effect ([CR 603.4]). Kodama of the East Tree.
    EnteredWithThisAbility,
    /// "If it has [ability]": there is such an object, and every one has the ability at index
    /// `ability` of the source's [`crate::Face::grants`], the one that
    /// [`crate::Modification::Grant`] of that index gives. It is the same ability whichever object
    /// gave it, such as a second card of that name or a copy of one. An object that has lost its
    /// abilities doesn't have it ([CR 613.1f]): "Layer 6: Ability-adding effects, keyword counters,
    /// ability-removing effects, and effects that say an object can't have an ability are applied."
    /// Only a resolving spell or ability asks it. Musician.
    ///
    /// [CR 613.1f]: https://yawgatog.com/resources/magic-rules/#R6131f
    HasGranted {
        object: Objects,
        ability: GrantIx,
    },
    Not(&'static Condition),
    /// Every one of them: "if ... and ...".
    All(&'static [Condition]),
    /// At least one of them: "if ... or ...".
    Any(&'static [Condition]),
    /// Whether this triggered ability's source has yet to perform the action this turn.
    /// The action is recorded by [`crate::Effect::MarkAbilityUsed`].
    AbilityNotUsedThisTurn,
    /// "If an opponent has cast a blue or black spell this turn": at least one of
    /// the named players cast a spell with any of these colors this turn.
    CastSpellOfColor(Players, Colors),
    /// They cast such a spell this turn. [Rules](super::casting_docs#castspellthisturn).
    CastSpellThisTurn(Players, &'static Filter),
    /// They attacked with such a creature this turn. [Rules](super::combat_docs#attackedwith).
    AttackedWith(Players, &'static Filter),
    /// They attacked with this many such creatures.
    /// [Rules](super::combat_docs#attackedwithatleast).
    AttackedWithAtLeast(Players, &'static Filter, u8),
    /// The same as of one combat. [Rules](super::combat_docs#attackedwiththiscombat).
    AttackedWithThisCombat(Players, &'static Filter),
    /// "If you attacked with total power 6 or greater."
    /// [Rules](super::combat_docs#attackedwithtotalpower).
    AttackedWithTotalPower(Players, u8),
    /// "You attacked with this creature this turn." [Rules](super::combat_docs#attackedwiththis).
    AttackedWithThis(Players),
    /// Such a source dealt them combat damage. [Rules](super::combat_docs#dealtcombatdamageby).
    DealtCombatDamageBy {
        players: Players,
        sources: &'static Filter,
    },
    /// This source dealt them combat damage. [Rules](super::combat_docs#dealtcombatdamagebythis).
    DealtCombatDamageByThis(Players),
    /// Such a source of theirs dealt it (freerunning).
    /// [Rules](super::combat_docs#dealtcombatdamagewith).
    DealtCombatDamageWith {
        players: Players,
        sources: &'static Filter,
    },
    /// A source of its type dealt it (prowl).
    /// [Rules](super::combat_docs#dealtcombatdamagewithtypeofthis).
    DealtCombatDamageWithTypeOfThis,
    /// "If you win", and with [`Condition::Not`], "if you don't win" or "if you lose": the
    /// instruction before was a clash ([`crate::KeywordEffect::Clash`]) and the ability's
    /// controller won it ([CR 701.30d]): "A player wins a clash if that player revealed a card
    /// with a higher mana value than all other cards revealed in that clash." Whirlpool Whelm,
    /// Broken Ambitions, Captivating Glance.
    ///
    /// [CR 701.30d]: https://yawgatog.com/resources/magic-rules/#R70130d
    WonClash,
    /// Echo's "if this permanent came under your control since the beginning of your last
    /// upkeep" ([CR 702.30a]), asked of the ability's source. It reads a mark the rules keep
    /// only in a game with a card that has echo (`vellum_kernel`'s `ObjectMarks::ECHO_DUE`).
    /// Avalanche Riders, Deranged Hermit, Karmic Guide ([`crate::Ability::echo`]).
    ///
    /// [CR 702.30a]: https://yawgatog.com/resources/magic-rules/#R70230a
    EchoDue,
    /// Whether the ability's source (`Objects::This`) came under its current controller's control
    /// this turn.
    CameUnderControlThisTurn,
    /// "Activate only if you've controlled this artifact continuously since the beginning of your
    /// most recent turn": the source hasn't come under your control since then (see CR 302.6),
    /// whether or not it is a creature. Rocket Launcher.
    ControlledSinceYourTurnBegan,
    /// "If it isn't renowned" with [`Condition::Not`], "as long as it's renowned": there is
    /// such an object, and every one is a renowned permanent ([CR 702.112b]): "Once a
    /// permanent becomes renowned, it stays renowned until it leaves the battlefield." Renown's
    /// intervening "if" ([`crate::Ability::renown`]), Consul's Lieutenant and Topan Freeblade
    /// ask it.
    ///
    /// [CR 702.112b]: https://yawgatog.com/resources/magic-rules/#R702112b
    Renowned(Objects),
    /// "If it has three or more colored mana symbols in its mana cost": there is such an object,
    /// and the mana cost of each has at least that many. A hybrid symbol counts once ([CR 107.4e]):
    /// "A hybrid mana symbol is also a colored mana symbol, even if one of its components is
    /// colorless." So does a Phyrexian one (see CR 107.4f). Generic, {X} and colorless symbols
    /// don't count, and an object with no mana cost has none. Omnath, Locus of All.
    ///
    /// [CR 107.4e]: https://yawgatog.com/resources/magic-rules/#R1074e
    ColoredManaSymbolsAtLeast(Objects, u8),
    /// "If it has a single target": there is such a spell or ability on the stack, and each has
    /// exactly one target. An object chosen twice counts twice, and one that is no longer legal still counts
    /// ([CR 115.9a]): "If the same object or player became a target more than once, each of those
    /// instances is counted separately." Captured by the Consulate, Grip of Chaos.
    ///
    /// [CR 115.9a]: https://yawgatog.com/resources/magic-rules/#R1159a
    HasSingleTarget(Objects),
    /// "If that spell targets a commander you control": one of the named spells on the stack
    /// has a target that is now a permanent, a commander and controlled by the ability's
    /// controller. It may be anyone's commander ([CR 903.3d]): "If an effect refers to
    /// controlling a commander, it refers to a permanent on the battlefield that is a
    /// commander." A target that has left the
    /// battlefield is no longer one. Ask it before the spell leaves the stack. Bane's
    /// Contingency.
    ///
    /// [CR 903.3d]: https://yawgatog.com/resources/magic-rules/#R9033d
    TargetsControlledCommander(Objects),
    /// "If [spell] would destroy [objects]": one of the named spells on the stack would itself
    /// destroy one of `objects` if it resolved right now. `objects` is read for the controller of
    /// the ability that asks. The spell's instructions are followed on a copy of the game, in
    /// order, with its targets that are still legal. What it does only after a choice or a random
    /// result, through damage, through a sacrifice or through a later trigger is no destruction by
    /// the spell. Neither is one that a replacement effect would replace (see [CR 701.8a],
    /// [CR 614.6]). [`crate::Foreseen`] says which instructions are followed. Ask it only as an
    /// ability resolves. Equinox.
    ///
    /// [CR 614.6]: https://yawgatog.com/resources/magic-rules/#R6146
    /// [CR 701.8a]: https://yawgatog.com/resources/magic-rules/#R7018a
    WouldDestroy {
        spell: Objects,
        objects: Objects,
    },
    /// "If you control neither creature": you control none of the named objects. A target that
    /// is illegal by now but still the object targeted is read all the same, so that one of
    /// yours that only gained shroud still counts as yours. Modify Memory.
    ControlsNoneOf(Objects),
    /// "If it's night", "if it's day", "if it's neither day nor night": the game has that
    /// designation (see CR 732.1). The Celestus, Brimstone Vandal and Tovolar, Dire Overlord.
    ItIs(crate::effect::TimeOfDay),
    /// "As long as this creature is paired with another creature": there is such an object,
    /// and every one is a creature paired by soulbond ([CR 702.95d]): "A creature can be
    /// paired with only one other creature." Wolfir Silverheart, Silverblade Paladin and
    /// Druid's Familiar ask it of themselves, and [`crate::Ability::soulbond`]'s intervening
    /// "if" asks, with [`Condition::Not`], whether its creatures are unpaired.
    ///
    /// [CR 702.95d]: https://yawgatog.com/resources/magic-rules/#R70295d
    Paired(Objects),
    /// "It's paired with a creature with soulbond" ([CR 702.95a]): there is such an object, and
    /// every one is paired, as [`Condition::Paired`] asks, with a creature that has soulbond now.
    /// One whose partner has lost its abilities is not. Only a rule change or an ability asks it:
    /// the layers, which settle what abilities the partner has, can't. Flowering Lumberknot.
    ///
    /// [CR 702.95a]: https://yawgatog.com/resources/magic-rules/#R70295a
    PairedWithSoulbond(Objects),
    /// "If the Ring has tempted you [N] or more times this game" (see CR 701.54c): each of the
    /// players has The Ring emblem at level `at_least` or higher. The emblem stops at level
    /// four, and no printed card counts past four. Frodo, Sauron's Bane and Bilbo's Ring.
    RingTempted {
        players: Players,
        at_least: u8,
    },
    /// "If you chose a creature other than [this] as your Ring-bearer", the intervening "if" of
    /// a "whenever the Ring tempts you" trigger ([`crate::TriggerEvent::RingTempts`]): the player
    /// chose a creature ([CR 701.54a]), and it was not the ability's source. A player with no
    /// creature chose none ([CR 701.54d]). The creature already their Ring-bearer may be chosen
    /// again, and counts. The choice does not change, so the ability need not ask again as it
    /// resolves ([`Condition::settled_by_event`]). Faramir, Field Commander.
    ///
    /// [CR 701.54a]: https://yawgatog.com/resources/magic-rules/#R70154a
    /// [CR 701.54d]: https://yawgatog.com/resources/magic-rules/#R70154d
    ChoseOtherRingBearer,
    /// "During your first, second, or third turns of the game" is `TurnsBegun(You, AtMost, 3)`
    /// with [`Condition::TurnOf`]: the number of turns of the game each of the players has
    /// begun, compared with a number. An extra turn is a turn that player takes and counts
    /// ([CR 500.7]): "Some effects can give a player extra turns. They do this by adding the
    /// turns directly after the specified turn." A skipped turn never begins and does not
    /// count. Spider-Man 2099 and Serra Avenger ask it as they are cast.
    ///
    /// [CR 500.7]: https://yawgatog.com/resources/magic-rules/#R5007
    TurnsBegun(Players, Comparison, u8),
    /// "If you ... haven't begun an extra turn this game" is `Not` of this: each of the players
    /// has begun a turn that an effect gave them (see CR 500.7), at any time this game. One that was
    /// skipped, or still waits, never began. H.M.S. Bounty, Unlikely Timeship.
    BegunExtraTurnThisGame(Players),
    /// "If you've cycled a card named [this card's name] [N] or more times this game"
    /// ([CR 702.29c]): the controller has, counting every card with that name and the time that
    /// triggered the ability. At most [`Condition::CYCLES_COUNTED`]. Yidaro, Wandering Monster.
    ///
    /// [CR 702.29c]: https://yawgatog.com/resources/magic-rules/#R70229c
    CycledThisNameAtLeast(u8),
    /// You cast another spell of this name this game.
    /// [Rules](super::casting_docs#castanotherofthisname).
    CastAnotherOfThisName,
    /// "If you've cast another such spell this turn." [Rules](super::casting_docs#castanother).
    CastAnother(&'static Filter),
    /// "If you controlled it": each of the objects is, or was as it last existed on the
    /// battlefield, controlled by one of the players. An object an earlier instruction moved
    /// is read from its last known information ([CR 608.2h]): "if it's no longer in that zone,
    /// or if the effect has moved it from a public zone to a hidden zone, the effect uses the
    /// object's last known information." Unyielding Gatekeeper and Hotshot Investigators.
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    WasControlledBy(Objects, &'static Players),
    /// "If a creature you controlled was destroyed this way": [`Condition::WasControlledBy`]
    /// of at least one of the objects, not of each (CR 608.2h, as there), so a stolen creature
    /// counts for the player who had it. Demonic Junker, and with [`Amount::PlayersWho`] Faerie
    /// Slumber Party's "for each opponent who controlled a creature returned this way".
    AnyWasControlledBy(Objects, &'static Players),
    /// "If a Pirate was exiled this way": a permanent this resolution exiled passed the filter as
    /// it last existed (CR 608.2h), whether it has returned since or was a token.
    ExiledMatching(Filter),
    /// "If you rolled doubles": two of the final results of the roll whose instructions are being
    /// carried out are equal, whatever the die's faces, the results ignored not among them (see CR
    /// 706.6). Celebr-8000.
    RolledDoubles,
    /// "If tribute wasn't paid" ([CR 702.104b]): "This condition is true if the opponent chosen
    /// as a result of the tribute ability didn't have the creature enter the battlefield with
    /// +1/+1 counters as specified by the creature's tribute ability." Of the ability's source:
    /// true unless it entered with its tribute counters ([`crate::Replacement::tribute`]), and
    /// true of a source no longer on the battlefield, whose trigger resolves anyway (Fanatic of
    /// Xenagos's ruling). Thunder Brute, Nessian Demolok and Oracle of Bones ask it.
    ///
    /// [CR 702.104b]: https://yawgatog.com/resources/magic-rules/#R702104b
    TributeNotPaid,
    /// "If it was blocking": the permanent whose departure triggered the ability was a
    /// blocking creature as it left ([CR 608.2h]): "the effect uses the object's last known
    /// information." A creature removed from combat first was not blocking ([CR 506.4]). Asked
    /// as the ability triggers and again as it resolves ([CR 603.4]). Guildsworn Prowler.
    ///
    /// [CR 506.4]: https://yawgatog.com/resources/magic-rules/#R5064
    /// [CR 603.4]: https://yawgatog.com/resources/magic-rules/#R6034
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    WasBlockingAtDeath,
    /// "If this creature has another activated ability" ([CR 602.1]): "Activated abilities have a
    /// cost and an effect. They are written as “[Cost]: [Effect.] [Activation instructions (if
    /// any).]”" The source of the activated ability that asks has at least one more, of its own
    /// or given by an effect. The others may be mana abilities, a basic land type's among them,
    /// and need not be ones that can be activated now, or on the battlefield at all, as cycling
    /// can't. A second instance of the asking ability is another ability. Only an activated
    /// ability asks it, which is itself the first of the two. Tazri, Stalwart Survivor.
    ///
    /// [CR 602.1]: https://yawgatog.com/resources/magic-rules/#R6021
    HasAnotherActivatedAbility,
    /// "You discarded this card this turn", as mayhem asks of its card
    /// ([`crate::CostKeyword::Mayhem`]): there is such an object, and every one is a card in a
    /// graveyard that this ability's controller discarded this turn and that has not left the
    /// graveyard since ([CR 400.7]): "An object that moves from one zone to another becomes a
    /// new object with no memory of, or relation to, its previous existence." Kept only in a
    /// game with a card that asks (`vellum_kernel`'s `Memo::DiscardedOn`).
    ///
    /// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
    YouDiscarded(Objects),
    /// "If a Bird, Frog, Otter, or Rat entered the battlefield under your control this turn"
    /// (Lilypad Village), and with `another`, "if another creature entered ..." (Waterspout
    /// Warden): at least one of `players` had a permanent enter under their control this turn
    /// that `filter` accepted as it entered, whatever happened to it afterwards
    /// ([CR 603.6a]): "Enters-the-battlefield abilities trigger when a permanent enters the
    /// battlefield." `another` does not count the asking object itself. The filter is read as
    /// the card prints it.
    ///
    /// [CR 603.6a]: https://yawgatog.com/resources/magic-rules/#R6036a
    EnteredThisTurnUnder {
        players: Players,
        filter: &'static Filter,
        another: bool,
    },
    /// [`Condition::EnteredThisTurnUnder`] of the turn before this one, whoever took it: "if you
    /// had another creature enter the battlefield under your control last turn" (Ephara, God of
    /// the Polis). Only a trigger's condition or a resolving ability reads it.
    EnteredLastTurnUnder {
        players: Players,
        filter: &'static Filter,
        another: bool,
    },
    /// "If you've sacrificed a Food this turn" (Bonecache Overseer): at least one of the
    /// players sacrificed this turn a permanent that the filter accepted as it last existed on
    /// the battlefield ([CR 701.21a]): "To sacrifice a permanent, its controller moves it from
    /// the battlefield directly to its owner's graveyard."
    ///
    /// [CR 701.21a]: https://yawgatog.com/resources/magic-rules/#R70121a
    SacrificedThisTurn(Players, &'static Filter),
    /// "If you put a counter on a creature this turn" (Lasting Tarfire): at least one of the
    /// named players put a counter of any kind on a permanent that the filter accepted as the
    /// counter was put, whoever controls it and whatever became of either since. Counters it was
    /// given as it entered count for the player who put them ([CR 122.6a]). The filter is read
    /// for the player who put the counter and as the card prints it.
    ///
    /// [CR 122.6a]: https://yawgatog.com/resources/magic-rules/#R1226a
    PutCounterOnThisTurn(Players, &'static Filter),
    /// "If a source you controlled dealt [n] or more damage this turn": one source dealt that much
    /// in all, whatever it was dealt to and however many times, while you controlled it.
    /// [Rules](super::combat_docs#onesourcedealtatleast).
    OneSourceDealtAtLeast(u8),
    /// A permanent of theirs was dealt excess damage.
    /// [Rules](super::combat_docs#dealtexcessdamage).
    DealtExcessDamage(Players),
    /// "If this ability has been activated four or more times this turn" (Dragon Whelp): players
    /// began to activate this ability of its source at least this many times this turn, this
    /// activation among them ([CR 602.2]): "To activate an ability is to put it onto the stack and
    /// pay its costs". An activation still on the stack, or countered, counts, and a copy of the
    /// ability was never activated. False once the source has left the battlefield. Only an
    /// activated ability that is no mana ability asks it.
    ///
    /// [CR 602.2]: https://yawgatog.com/resources/magic-rules/#R6022
    ActivatedAtLeastThisTurn(u8),
    /// "If an Assassin crewed it this turn" (Adrestia): a creature that the filter accepted as it
    /// was tapped to pay for this Vehicle's crew ability crewed it this turn ([CR 702.122c]): "A
    /// Vehicle is 'crewed by' a creature if that creature was tapped to pay the cost to activate
    /// that Vehicle's crew ability." Whatever became of the creature since changes nothing. The
    /// filter is read for the player who activated the crew ability.
    ///
    /// [CR 702.122c]: https://yawgatog.com/resources/magic-rules/#R702122c
    CrewedThisTurnBy(&'static Filter),
    /// "If two cards that share a card type were milled this way": two of these objects have a
    /// card type in common ([CR 205.2b]): "Some objects have more than one card type (for
    /// example, an artifact creature)." A card is read as it is where it went, and fewer than
    /// two objects share none.
    ///
    /// [CR 205.2b]: https://yawgatog.com/resources/magic-rules/#R2052b
    ShareCardType(Objects),
    /// "If all cards exiled with this Saga share a card type": one card type is common to every
    /// one of these objects, where [`Condition::ShareCardType`] asks it of any two. A single object
    /// shares its types with itself, and it is true of no objects at all, as the rulings of
    /// All Good Things... say.
    AllShareCardType(Objects),
    /// These cards have a color in common.
    ShareColor(Objects),
    /// "Unless either one is a color the other isn't", said the other way round: there are two
    /// or more of these objects, and all of them have exactly the same colors. Colorless is the
    /// same as colorless ([CR 105.2c]): "A colorless object has no color." Of one object, as when
    /// the other of two targets has become illegal, it is false, since there is nothing to
    /// compare it with. Dead Ringers.
    ///
    /// [CR 105.2c]: https://yawgatog.com/resources/magic-rules/#R1052c
    SameColors(Objects),
    /// At least `count` objects among these have one name in common. Each counts once
    /// per name, and an object without a name contributes nothing.
    ShareNameAtLeast {
        /// The objects to count by their current names.
        among: &'static Objects,
        /// The number that must share a name.
        count: u8,
    },
    /// It is the first such spell this turn. [Rules](super::casting_docs#firstcastthisturn).
    FirstCastThisTurn {
        filters: &'static [Filter],
        besides_this: bool,
    },
    /// "If [condition] as you cast this spell." [Rules](super::casting_docs#ascast).
    AsCast(&'static Condition),
    /// "If any of those results was [n] or higher" (CR 706.2): whether the triggering die-rolling
    /// event had a non-ignored final result of at least `n`. Farideh, Devil's Chosen. Of a trigger
    /// on one die ([`crate::TriggerEvent::RolledAtLeast`]), "if you rolled [n] or higher".
    RolledAtLeast(u8),
    /// "If you played a land this turn" (River of Tears): the ability's controller has played at
    /// least one land this turn ([CR 305.2a]). A land an effect put onto the battlefield was not
    /// played.
    ///
    /// [CR 305.2a]: https://yawgatog.com/resources/magic-rules/#R3052a
    PlayedLandThisTurn,
    /// "If you had 200 or more cards in your starting deck": the starting deck of the ability's
    /// controller had at least this many cards, those of a Commander game counting the commander
    /// (`vellum_kernel`'s `State::starting_deck_len`). Whtz, the Bibliophile.
    StartingDeckAtLeast(u16),
    /// "With this many or more matching cards above it": the first object is a card in its
    /// owner's graveyard, and at least that many cards matching the filter lie above it, put there
    /// later ([CR 404.2](https://yawgatog.com/resources/magic-rules/#R4042)): "Each graveyard is
    /// kept in a single face-up pile." Nether Shadow.
    CardsAboveInGraveyard(Objects, &'static Filter, u8),
    /// "With a matching card directly above it": the first object is a card in its owner's
    /// graveyard, and the card put there next after it, the one lying on it, matches the filter
    /// ([CR 404.2](https://yawgatog.com/resources/magic-rules/#R4042)): "Each graveyard is kept
    /// in a single face-up pile." Death Spark.
    CardDirectlyAboveInGraveyard(Objects, &'static Filter),
    /// "If you had no cards in hand at the beginning of this turn": each of the players had an empty
    /// hand as the turn began, before its first step ([CR 500.1](https://yawgatog.com/resources/magic-rules/#R5001)). Mindstorm Crown.
    HadNoCardsInHandAtTurnStart(Players),
    /// "If Rasputin started the turn untapped" ([CR 110.5](https://yawgatog.com/resources/magic-rules/#R1105)): each of the objects was on the
    /// battlefield and untapped as this turn began, before anything untapped in its first step. One
    /// that entered or phased in since didn't start the turn. Rasputin Dreamweaver.
    StartedTurnUntapped(Objects),
    /// "If you were the monarch as the turn began" ([CR 726.1](https://yawgatog.com/resources/magic-rules/#R7261)): there is such a player, and
    /// each held the designation as this turn began, before its first step, whoever has been the
    /// monarch since. Knights of the Black Rose.
    BeganAsMonarch(Players),
    /// "Who cast a spell this turn with the same name as that card" (see CR 201.2a): each of the
    /// players cast a spell this turn, whatever became of it, that has a name in common with one of
    /// the objects. A copy that was not cast does not count (see CR 707.10). Grim Reminder.
    PlayerCastSameNameThisTurn(Players, &'static Objects),
    /// "That color is the most common color among all permanents or is tied for most common": a
    /// permanent counts once for each of its colors (see CR 105.2). No color is, with none colored.
    MostCommonColor(Colors),
    /// "The chosen color is the most common color among nontoken permanents the chosen player
    /// controls but isn't tied for most common": the color and the player are those that the
    /// permanent with the ability chose as it entered, whoever controls it now. Each nontoken
    /// permanent counts once for each of its colors (see CR 105.2), and a colorless one for none.
    /// False for a tie, with no colored permanent there, and with no color or player chosen. Call
    /// to Arms.
    ChosenColorMostCommon,
    /// What dealt "you" damage this turn or this game ([`super::PlayerDamage`]).
    DamageHistory(super::PlayerDamage),
    /// "During the declare attackers step and only if you're attacking two or more opponents":
    /// it is that step of your turn, and your creatures are attacking at least two opponents
    /// themselves. A creature attacking a planeswalker or battle attacks no player (see
    /// [CR 508.1b](https://yawgatog.com/resources/magic-rules/#R5081b)). Nemesis Phoenix.
    DeclareAttackersWithMultipleDefenders,
    /// "If you search your library this way": a search of this resolution looked through a
    /// library ([CR 701.23]). Aether Searcher.
    ///
    /// [CR 701.23]: https://yawgatog.com/resources/magic-rules/#R70123
    SearchedLibraryThisWay,
    /// "If you guessed correctly for a card named [this card]" (Spire Phantasm): the game's setup
    /// says whether "you" did while drafting, which nobody did in a game with no draft.
    GuessedInDraft(&'static str),
    /// "If it's an art sticker": the sticker whose placement triggered this ability
    /// ([`crate::Trigger::puts_sticker`]) was of this kind. The event carries the kind, so it is
    /// known even once the object it was put on has left.
    PlacedSticker(crate::StickerKind),
}
