//! [`Condition`], the vocabulary of what may be true or false of the game.

use crate::Colors;
use crate::CounterKind;
use crate::cost::CastingKind;
use crate::effect::{Amount, Objects, Players};
use crate::filter::Filter;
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
    /// "If that creature was cast for its warp cost": there is such an object, and each one's
    /// own spell was cast with this kind of cost, whoever cast it. It reads of any permanent
    /// what [`Condition::Paid`] reads of the ability's own source. A permanent that was not cast,
    /// as a token or a copy of a permanent, paid nothing ([CR 707.2]): "Other effects
    /// (including type-changing and text-changing effects), status, counters, and stickers are
    /// not copied." Full Bore says it of its target.
    ///
    /// [CR 707.2]: https://yawgatog.com/resources/magic-rules/#R7072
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
    /// "If you've been attacked this step" on Defiant Stand and Heavy Fog. In the
    /// declare attackers step, a creature attacks the player, a planeswalker they
    /// control or a battle they protect (see [CR 506.2](https://yawgatog.com/resources/magic-rules/#R5062)).
    BeenAttackedThisStep(Players),
    /// "If they didn't attack you that turn" with [`Condition::Not`]: one of `attacker` attacked
    /// one of `defender` this turn ([CR 508.6]): "A player has “attacked [a player]” if the first
    /// player declared one or more creatures as attackers attacking the second player". An attack
    /// on a planeswalker or a battle attacks no player. Kept only in a game with a card that reads
    /// it. Faramir, Prince of Ithilien.
    ///
    /// [CR 508.6]: https://yawgatog.com/resources/magic-rules/#R5086
    AttackedPlayerThisTurn {
        attacker: Players,
        defender: Players,
    },
    /// "If they were attacked this turn by an Assassin you controlled": as
    /// [`Condition::AttackedPlayerThisTurn`], with a creature that `filter` accepted as it was
    /// declared ([CR 508.6]), whatever became of it or of either player since. Ramses.
    AttackedPlayerThisTurnWith {
        attacker: Players,
        filter: &'static Filter,
        defender: Players,
    },
    /// "If a player attacked you during their last turn": one of these players attacked the
    /// ability's controller in the most recent turn of that player's own to have ended (see CR 508.6).
    /// Turns of other players in between change nothing, an extra turn of that player is their last
    /// one, and an attack on a planeswalker or a battle attacks no player. Kept only in a game with a
    /// card that reads it. Avenge.
    AttackedYouLastTurn(Players),
    /// "If none of those creatures attacked you" with [`Condition::Not`]: one of these players
    /// declared an attacker attacking the ability's controller this combat (see CR 508.6), whatever
    /// became of the creature since. An attack on a planeswalker or a battle attacks no player, and
    /// an earlier combat of the turn is not read. Kept only in a game with a card that reads it.
    /// Firemane Commando.
    AttackedYouThisCombat(Players),
    /// "If that opponent has more life than another of your opponents": one of these players has more
    /// life (see CR 119.1) than some opponent of the ability's controller. Never true in a game with
    /// one opponent, who has no other to be ahead of. Breena, the Demagogue.
    HigherLifeThanAnotherOpponent(Players),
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
    /// "If you cast it": there is such an object, and every one is a permanent that was a
    /// spell its controller cast, which became that permanent as it resolved. A copy of a
    /// spell was not cast ([CR 707.10]): "a copy of a spell isn't cast". A permanent that was
    /// put onto the battlefield, or that left and came back, is a new object that was not
    /// (see [CR 400.7]). An ability whose source has left the battlefield asks what the source
    /// was ([CR 608.2h]): "the effect uses the object's last known information." Kept only in a
    /// game with a card that asks (`vellum_kernel`'s `Memo::Cast`).
    ///
    /// [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
    /// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    Cast(Objects),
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
    /// "If it's attacking a battle": there is such an object, and every one is an attacking
    /// creature whose attack is on a battle now. One put onto the battlefield attacking a battle
    /// counts, and one stops counting as the battle leaves combat (see [CR 506.4c]): "It
    /// continues to be an attacking creature, although it is not attacking any player,
    /// planeswalker, or battle." Rampaging Geoderm.
    ///
    /// [CR 506.4c]: https://yawgatog.com/resources/magic-rules/#R5064c
    AttackingBattle(Objects),
    /// "As long as it's attacking alone": there is such an object, and it is the only attacking
    /// creature now ([CR 506.5]): "A creature is attacking alone if it's attacking but no other
    /// creatures are." It may have been declared with others that have since left combat.
    /// [`crate::Trigger::attacks_alone`] asks how many were declared instead.
    ///
    /// [CR 506.5]: https://yawgatog.com/resources/magic-rules/#R5065
    AttackingAlone(Objects),
    /// "As long as it attacked a battle this turn": there is such an object, and every one was
    /// declared as an attacker attacking a battle this turn, whatever became of the battle or
    /// of the attack since ([CR 508.1b]): "the active player announces which player,
    /// planeswalker, or battle each of the chosen creatures is attacking." A creature put onto
    /// the battlefield attacking never "attacked" ([CR 508.4]). Kept only in a game with a card
    /// that asks (`vellum_kernel`'s `Memo::AttackedBattle`). War Historian.
    ///
    /// [CR 508.1b]: https://yawgatog.com/resources/magic-rules/#R5081b
    /// [CR 508.4]: https://yawgatog.com/resources/magic-rules/#R5084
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
    /// "If you've completed a dungeon": there is such a player, and every one has completed
    /// at least one dungeon this game ([CR 309.7]): "A player completes a dungeon as that
    /// dungeon card is removed from the game."
    ///
    /// [CR 309.7]: https://yawgatog.com/resources/magic-rules/#R3097
    CompletedDungeon(Players),
    /// Whether the player has completed the dungeon with this printed name.
    CompletedDungeonNamed(Players, &'static str),
    /// "If {R}{R} was spent to cast it": at least each colored or colorless mana symbol in
    /// `ManaCost`, and at least its total mana, was spent to cast this spell or the spell that
    /// became this permanent. Vibrance checks `{R}{R}` and `{G}{G}` on its enters triggers (both
    /// at trigger time and on resolution, [CR 603.4]). A copy of a spell was not cast and
    /// fails the check (see CR 707.10). Kept only in a game with a card that reads it
    /// (`vellum_kernel`'s `Capability::ManaSpent`).
    ///
    /// [CR 603.4]: https://yawgatog.com/resources/magic-rules/#R6034
    SpentMana(ManaCost),
    /// "If mana from a [subtype] was spent to activate this ability", of the activated ability that
    /// asks. The permanent is judged as it makes the mana ([CR 106.3]): "If mana is produced by an
    /// ability, the source of that mana is the source of that ability". So a Treasure sacrificed
    /// for the mana counts. A copy of the ability was put on the stack and not activated, so the
    /// condition fails for it. Only an ability with no X asks it, because the ability's stack
    /// entry keeps the answer where it would keep X. Jetmir's Fixer.
    ///
    /// [CR 106.3]: https://yawgatog.com/resources/magic-rules/#R1063
    ActivationSpentFrom(crate::Subtype),
    /// "If {S} was spent to cast this spell", of the object itself, on the stack or as the permanent
    /// enters: whether [`Amount::SnowManaSpent`] is one or more. Berg Strider.
    SpentSnowMana,
    /// "If {S} of any of that spell's colors was spent to cast it", of the spell that a "whenever you
    /// cast" ability triggered on: whether some mana a snow permanent made, spent on the spell, was of
    /// one of the colors the spell had as its cost was paid. A colorless spell has none. Boreal
    /// Outrider.
    SpentSnowManaOfSpellsColor,
    /// "If that spell's mana cost or that ability's activation cost contains {X}", the intervening
    /// "if" of an ability that triggers on a spell being cast or an ability being activated: an
    /// {X} symbol is in the spell's mana cost, or in the ability's activation cost
    /// ([CR 602.2b]): "An activated ability's analog to a spell's mana cost (as referenced in rule
    /// 601.2f) is its activation cost." X announced as 0 is still an {X}. "−X" and "Pay X life"
    /// have no {X} symbol, and an additional cost is no part of a mana cost. The cost does not
    /// change, so the ability need not ask again as it resolves
    /// ([`Condition::settled_by_event`]). Unbound Flourishing.
    ///
    /// [CR 602.2b]: https://yawgatog.com/resources/magic-rules/#R6022b
    ActivationCostHasX,
    /// "Whenever a player activates an ability ... with {T} in its activation cost", the
    /// intervening "if" of an ability that triggers on an ability being activated: the {T}
    /// symbol is in that ability's activation cost ([CR 107.5]): "The tap symbol is {T}." A
    /// cost that taps other permanents, or has {Q}, has none. The cost does not change, so the
    /// ability need not ask again as it resolves ([`Condition::settled_by_event`]). Imprison.
    ///
    /// [CR 107.5]: https://yawgatog.com/resources/magic-rules/#R1075
    ActivationCostHasTap,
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
    /// "If you've cast a spell with mana value 4 or greater this turn" (Rhino, Barreling
    /// Brute): at least one of the named players cast a spell this turn that the filter
    /// accepted as it became cast, whatever happened to the spell afterwards. A spell's mana
    /// value then includes the value chosen for X ([CR 202.3e]). The filter is read for the
    /// player who cast the spell and as the card prints it, without the asking object's
    /// text changes.
    ///
    /// [CR 202.3e]: https://yawgatog.com/resources/magic-rules/#R2023e
    CastSpellThisTurn(Players, &'static Filter),
    /// "If you attacked with a Spacecraft this turn" (Thaumaton Torpedo): at least one of the
    /// named players declared as an attacker this turn a creature that the filter accepted as
    /// it was declared, whatever happened to it afterwards. A creature put onto the battlefield
    /// attacking never "attacked" for effects (see CR 508.4). The filter is read for the player
    /// who attacked and as the card prints it, without the asking object's text changes.
    AttackedWith(Players, &'static Filter),
    /// "As long as you attacked with three or more Merfolk this turn" (Deepway Navigator):
    /// at least one of the named players attacked this turn with this many different creatures
    /// that the filter accepted as they became attacking creatures ([CR 508.1k]). One that attacks
    /// in two combats is one creature, and one that has left the battlefield since still counts,
    /// but the new object it returns as is another one (see CR 400.7). The filter is read as
    /// [`Condition::AttackedWith`] reads its own.
    ///
    /// [CR 508.1k]: https://yawgatog.com/resources/magic-rules/#R5081k
    AttackedWithAtLeast(Players, &'static Filter, u8),
    /// "If a Pirate and a Vehicle attacked this combat" (Fearless Swashbuckler), which is two of
    /// these in [`Condition::All`]: [`Condition::AttackedWith`], asked of the current combat
    /// phase alone. One creature that both filters accept satisfies both, and one that has left
    /// combat or the battlefield since it was declared still attacked.
    AttackedWithThisCombat(Players, &'static Filter),
    /// "If you attacked with creatures with total power 6 or greater this combat" (pack tactics):
    /// at least one of the named players declared attackers this combat phase whose powers added
    /// up to this much as they became attacking creatures (see CR 508.1k). What becomes of the
    /// attackers or of their power afterwards changes nothing, and a creature put onto the
    /// battlefield attacking never "attacked" (see CR 508.4).
    AttackedWithTotalPower(Players, u8),
    /// "You attacked with this creature this turn" (Goblin Researcher): one of these players declared
    /// this object as an attacker. As the condition of a permission ([`crate::CastTerms::only_if`]),
    /// it is of a card exiled with the creature by
    /// [`exile_linked`](crate::effect::build::exile_linked), which remembers the attack after the
    /// creature has left. A new object it becomes hasn't attacked (see CR 400.7).
    AttackedWithThis(Players),
    /// "An opponent was dealt combat damage by a legendary creature this turn" (Blitzball): at
    /// least one of the named players was dealt combat damage this turn by a source that the
    /// filter accepted as it dealt the damage, whatever became of it since and whoever controls
    /// it ([CR 608.2i]). The filter is read for the source's controller and as the card prints
    /// it, without the asking object's text changes.
    ///
    /// [CR 608.2i]: https://yawgatog.com/resources/magic-rules/#R6082i
    DealtCombatDamageBy {
        players: Players,
        sources: &'static Filter,
    },
    /// "An opponent was dealt combat damage by this creature this turn": the ability's source dealt
    /// at least one of the named players combat damage this turn. A source that has left the
    /// battlefield is read as it last existed there ([CR 608.2h]): "the effect uses the object's
    /// last known information." One that returned is a new object, which dealt none (see CR
    /// 400.7). Beside [`Condition::DealtCombatDamageBy`] in a [`Condition::Any`] and counted with
    /// [`crate::Amount::PlayersWho`], it is "the number of your opponents who were dealt combat
    /// damage by this creature or a Dragon this turn" (Estinien Varlineau).
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    DealtCombatDamageByThis(Players),
    /// "If you dealt combat damage to a player this turn with an Assassin or commander"
    /// (freerunning, [`crate::CostKeyword::Freerunning`], [CR 702.173a]): at least one of the
    /// named players dealt combat damage to a player this turn with a source that they
    /// controlled and that the filter accepted as it dealt the damage, whatever became of it
    /// since (see CR 608.2i). The player dealt the damage may be anyone. The filter is read as
    /// [`Condition::DealtCombatDamageBy`] reads it.
    ///
    /// [CR 702.173a]: https://yawgatog.com/resources/magic-rules/#R702173a
    DealtCombatDamageWith {
        players: Players,
        sources: &'static Filter,
    },
    /// "If you dealt combat damage to a player this turn with a [creature type]" of the card
    /// itself (prowl, [`crate::CostKeyword::Prowl`], [CR 702.76a]): the damage was dealt by a
    /// source that you controlled and that had, as it dealt it, a creature type that this card has
    /// now. A game notes the types that the cards with prowl print.
    ///
    /// [CR 702.76a]: https://yawgatog.com/resources/magic-rules/#R70276a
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
    /// "If you've cast another spell named [this spell's name] this game", asked by a spell as it
    /// resolves: its controller cast a spell with that name at any time this game, other than this
    /// one, whatever became of it ([CR 601.2i]): "then the spell becomes cast." A copy that was not
    /// cast never counts ([CR 707.10]): "a copy of a spell isn't cast".
    ///
    /// [CR 601.2i]: https://yawgatog.com/resources/magic-rules/#R6012i
    /// [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
    CastAnotherOfThisName,
    /// "If you've cast another [filter] spell this turn": the controller cast a spell that the
    /// filter accepted as it became cast (see CR 601.2i), before or after this object and whatever
    /// became of it, other than this object itself. A copy of a spell never counts
    /// (see CR 707.10). An object that wasn't cast needs only one such spell, and so does a card
    /// that asks before it is cast ([`crate::Face::cast_only_if`]). Asked by a spell, or as a
    /// permanent enters or by its own "when this enters". Dream Thief, Talara's Battalion.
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
    /// "If tribute wasn't paid" ([CR 702.104b]): "This condition is true if the opponent chosen
    /// as a result of the tribute ability didn't have the creature enter the battlefield with
    /// +1/+1 counters as specified by the creature's tribute ability." Of the ability's source:
    /// true unless it entered with its tribute counters ([`crate::Replacement::tribute`]), and
    /// true of a source no longer on the battlefield, whose trigger resolves anyway (Fanatic of
    /// Xenagos's ruling). Thunder Brute, Nessian Demolok and Oracle of Bones ask it.
    ///
    /// [CR 702.104b]: https://yawgatog.com/resources/magic-rules/#R702104b
    TributeNotPaid,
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
    /// "If a creature or planeswalker an opponent controlled was dealt excess damage this turn"
    /// (Rith, Liberated Primeval): one that any of these players controlled as it was dealt the
    /// damage, by one source or by several at once, in combat or not ([CR 120.10]): "If those
    /// sources together dealt an amount of damage to a creature greater than lethal damage, excess
    /// damage equal to the difference was dealt to that creature." Whatever became of it since
    /// changes nothing.
    ///
    /// [CR 120.10]: https://yawgatog.com/resources/magic-rules/#R12010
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
    /// "If it's the first instant spell, the first sorcery spell, or the first Otter spell other
    /// than Alania you've cast this turn" (Alania, Divergent Storm): the spell that triggered
    /// the ability was, for one of `filters`, the first its caster cast this turn that the
    /// filter accepted as it became cast ([CR 601.2i]): "the spell becomes cast." With
    /// `besides_this`, the spell that became the asking permanent is not counted. It is a fact
    /// of the event that cannot change, so the ability says it with
    /// [`crate::Ability::triggers_while`].
    ///
    /// [CR 601.2i]: https://yawgatog.com/resources/magic-rules/#R6012i
    FirstCastThisTurn {
        filters: &'static [Filter],
        besides_this: bool,
    },
    /// "If [condition] as you cast this spell": whether the condition held as this spell became
    /// cast ([CR 601.2i]): "the spell becomes cast." Its costs were paid by then, and nothing
    /// that happens later changes the answer. A copy of the spell was never cast, so it answers
    /// no ([CR 707.10]): "a copy of a spell isn't cast". Only a spell's own ability asks it.
    /// Steer Clear asks it of "you controlled a Mount".
    ///
    /// [CR 601.2i]: https://yawgatog.com/resources/magic-rules/#R6012i
    /// [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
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
    /// "If you had no cards in hand at the beginning of this turn": each of the players had an empty
    /// hand as the turn began, before its first step ([CR 500.1](https://yawgatog.com/resources/magic-rules/#R5001)). Mindstorm Crown.
    HadNoCardsInHandAtTurnStart(Players),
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
    /// What dealt "you" damage this turn or this game ([`super::PlayerDamage`]).
    DamageHistory(super::PlayerDamage),
}
