//! [`Memo`]: one thing an object remembers.
//! Implements: none. Describes each memo and how the store retains it.

use vellum_card::{CastingKinds, ManaColor, ModeIx, ModePicks, Sector};

use super::{Layout, Link, ObjectMarks, Small, Zone};
use crate::attractions::AttractionPlace;
use crate::chosen::ChosenValue;
use crate::ids::Seat;
use crate::player_set::PlayerSet;

#[cfg(doc)]
use super::State;

/// One thing an object remembers. A new kind is a variant here, its arm in each of the
/// methods below and its reader. The derived hash includes the variant's position, so append
/// new variants and record their numbers in `table/tests/layout_contract.rs`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Memo<L: Layout = Small> {
    /// The permanent's spell was cast with these kinds of cost paid, a kicker cost among
    /// them or an evoke cost
    /// (see [CR 702.33d](https://yawgatog.com/resources/magic-rules/#R70233d): "If a spell's
    /// controller declares the intention to pay any of that spell's kicker costs, that
    /// spell has been 'kicked.'"). Never the empty set: a permanent whose spell paid none
    /// remembers nothing.
    Paid(CastingKinds),
    /// The value of X the permanent's spell was cast with, for its enters abilities
    /// (see [CR 107.3m](https://yawgatog.com/resources/magic-rules/#R1073m)): "the value of X
    /// for that ability is the same as the value of X for that spell". Never 0, which is
    /// what a permanent with no such memo answers. An instant or sorcery spell remembers its X from
    /// when it starts to resolve, for its stack entry is gone by the time it deals damage, only in a
    /// game with a card that may have protection from a mana value
    /// ([`crate::Capability::ClassProtection`]).
    X(L::Count),
    /// The card in exile was exiled by an ability of the object in this slot, whose linked
    /// ability refers to the cards "exiled with" it
    /// (see [CR 607.2a](https://yawgatog.com/resources/magic-rules/#R6072a)): "If an object has
    /// an activated or triggered ability printed on it that instructs a player to exile one
    /// or more cards and an ability printed on it that refers either to 'the exiled cards'
    /// or to cards 'exiled with [this object],' these abilities are linked."
    ///
    /// It names one object ([`Link`]): the card stays exiled with it after it has left its zone or
    /// ceased to exist, and is never exiled with a new object in the same slot.
    ExiledWith(Link<L>),
    /// The card in exile was exiled until this permanent leaves the battlefield, which
    /// returns it
    /// (see [CR 610.3](https://yawgatog.com/resources/magic-rules/#R6103)): "Some one-shot
    /// effects cause an object to change zones 'until' a specified event occurs."
    ///
    /// It names one object ([`Link`]): a new permanent in the same slot (see CR 400.7) is never
    /// the one the card waits for, even if the card was not returned as the old one left.
    ExiledUntil(Link<L>),
    /// The value the permanent chose as it entered: a color, a creature type or a card name
    /// (see [CR 614.12a](https://yawgatog.com/resources/magic-rules/#R61412a)): "If a replacement
    /// effect that modifies how a permanent enters the battlefield requires a choice, that
    /// choice is made before the permanent enters the battlefield." It is no copiable value (see
    /// CR 707.2): a copy of the permanent makes its own choice as it enters, and a permanent that
    /// becomes a copy keeps this one. Or the creature type chosen for the targets of the spell, as
    /// it was cast (see CR 601.2c).
    Chosen(ChosenValue<L>),
    /// The card the permanent really is, at this game index, while a copy effect gives it the
    /// values of another ([`crate::effects::copy`]): its definition field names the one it
    /// copies, so that every reader of its values reads them as it would of any object, and
    /// this is what it is again once it leaves the battlefield (see [CR 707.2]): "When copying an
    /// object, the copy acquires the copiable values of the original object's characteristics".
    /// A token that was made as a copy has none, since it is what it copied wherever it is (see
    /// CR 111.3), until another copy effect applies to it. Read it with
    /// [`State::own_card`](crate::State::own_card).
    ///
    /// [CR 707.2]: https://yawgatog.com/resources/magic-rules/#R7072
    Really(L::Card),
    /// The permanent was put onto the battlefield by an ability of this object, whose other
    /// abilities refer to it: an Aura's "enchant creature put onto the battlefield with this
    /// Aura", and its "that creature" once the Aura has left. It names one object ([`Link`]), as
    /// [`Memo::ExiledWith`] does: an ability of the Aura still on the stack after the Aura left
    /// finds the permanent, and a new object in the Aura's slot (see CR 400.7) never does. A token
    /// that an ability of the object created has one too, as "all tokens created with this
    /// enchantment" asks ([`vellum_card::Filter::CreatedWithThis`]), in a game with
    /// [`crate::Capability::LinksCreatedTokens`].
    PutOntoBattlefieldWith(Link<L>),
    /// The phased-out permanent phased out under this player's control, who is not the player
    /// who put it onto the battlefield: it phases in during that player's untap step
    /// (see [CR 702.26a]): "all phased-out permanents that had phased out under that player's
    /// control “phase in.”" A permanent without it phased out under its base controller's
    /// control, or indirectly ([`crate::phasing`]). An attachment that phased out directly also has
    /// it, whoever the player is, once what it is attached to has phased out after it.
    ///
    /// [CR 702.26a]: https://yawgatog.com/resources/magic-rules/#R70226a
    PhasedOutUnder(Seat),
    /// The card is one of the cards of the merged permanent in this slot, other than the
    /// card in the permanent's own slot (see [CR 731.2]): "That permanent becomes a merged
    /// permanent represented by the card or copy that represented that object in addition to
    /// any other components that were representing it." It waits in [`Zone::Merged`], in no
    /// battlefield list, and goes where the permanent goes as it leaves the battlefield
    /// ([`State::pile`]). Which card is on top is the permanent's copiable values' to say
    /// ([`crate::query::Copiable::merged_with`]).
    ///
    /// [CR 731.2]: https://yawgatog.com/resources/magic-rules/#R7312
    PartOf(L::Slot),
    /// The card the permanent really is ([`Memo::Really`]) was face down when a card merged
    /// over it, and stays a face-down component of the merged permanent, which only these
    /// players know (see [CR 731.2e]): "If a merged permanent contains face-up and face-down
    /// components, the permanent's status is determined by its topmost component." The
    /// merged permanent itself is face up, so its slot is known to all ([`State::knows`]); this
    /// says who knows the card behind it ([`State::knows_card_really_is`]). It is revealed as the
    /// permanent leaves the battlefield (see CR 708.9).
    ///
    /// [CR 731.2e]: https://yawgatog.com/resources/magic-rules/#R7312e
    FaceDownUnder(PlayerSet),
    /// The card was under the merged or melded permanent whose own card this is when that
    /// permanent was exiled, and the two went to exile together. It names that card in exile
    /// by its slot and incarnation ([`Link`]): once the card leaves exile, it and any later
    /// object in its slot are no longer part of the group, even if the card is exiled again. An effect that can
    /// find one of the cards the permanent became finds every one of them (see [CR 713.8c]):
    /// "If an effect can find the new object that a melded permanent becomes as it leaves the
    /// battlefield, it finds both cards." The same holds of a merged permanent (see
    /// [CR 731.3c]). Kept while the card stays in exile.
    ///
    /// [CR 713.8c]: https://yawgatog.com/resources/magic-rules/#R7138c
    /// [CR 731.3c]: https://yawgatog.com/resources/magic-rules/#R7313c
    ExiledFromPileOf(Link<L>),
    /// This permanent entered by resolving a face-down spell cast for morph (see CR 702.37c),
    /// or by resolving one an effect cast face down.
    Morphed,
    /// This face-down spell, or the permanent it became, was cast face down by an effect
    /// that turns the permanent face up as it is used, Illusionary Mask's: "If the creature
    /// that spell becomes as it resolves has not been turned face up and would assign or deal
    /// damage, be dealt damage, or become tapped, instead it's turned face up and assigns or
    /// deals damage, is dealt damage, or becomes tapped." A replacement effect of the
    /// permanent's own, which outlasts the effect that made it (`vellum_card`'s
    /// `CastFace::DownTurnedUpWhenUsed`), kept by the spell and then by the permanent.
    TurnsUpWhenUsed,
    /// This permanent was a spell that its controller cast, which became it as it resolved:
    /// what "if you cast it" asks ([`vellum_card::Condition::Cast`]). A copy of a spell was
    /// not cast (see [CR 707.10]): "a copy of a spell isn't cast". A copy of a card that a
    /// player casts was (see [CR 707.12]), and it is a token like any copy, so its spell
    /// keeps this too while it is on the stack. Kept only in a game with a card that asks
    /// ([`crate::Capability::RemembersCast`]).
    ///
    /// [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
    /// [CR 707.12]: https://yawgatog.com/resources/magic-rules/#R70712
    Cast,
    /// A Class level (see [CR 717.2b]): "A level is a designation that any permanent can
    /// have." The memo stays with the same object through copy and type changes.
    ///
    /// [CR 717.2b]: https://yawgatog.com/resources/magic-rules/#R7172b
    ClassLevel(u8),
    /// A solved designation (see [CR 720.3b]): "Once a permanent becomes solved, it stays
    /// solved until it leaves the battlefield."
    ///
    /// [CR 720.3b]: https://yawgatog.com/resources/magic-rules/#R7203b
    Solved,
    /// The monstrous designation (see CR 701.37b): neither an ability nor a copiable value.
    Monstrous,
    /// This attacker is in the band identified by the first member's slot number at
    /// declaration. The number still identifies the band if that creature leaves combat. A
    /// bare slot: the number is only compared between members' memos, never read as an
    /// object (the kernel contract, "Object references", says why).
    CombatBand(L::Slot),
    /// The prepared designation and the copy it created, while that copy remains in exile
    /// or is being cast (see CR 723.3a–c). Phasing out removes the copy but preserves the memo.
    /// A bare slot: every way the copy can leave exile, other than being cast, sets it to
    /// `None` first (the kernel contract, "Object references", says why).
    Prepared(Option<L::Slot>),
    /// This permanent used a permission to cast from a graveyard this turn: `None`, its one for a
    /// spell each turn ([`vellum_card::Ability::cast_from_graveyard_each_turn`]), or the one for a
    /// card of this card type, by its place in [`crate::chosen::CARD_TYPES`]
    /// ([`vellum_card::Ability::PLAY_FROM_GRAVEYARD_EACH_TYPE`]), one memo for each type. Each turn
    /// begins with none ([`State::forget_used_this_turn`]); a permanent entering later is new.
    CastFromGraveyard(Option<u8>),
    /// The controller the layer results last gave this permanent, where that is not its base
    /// controller: what the next results are compared with to find a permanent whose
    /// controller a static ability changed ([`State::note_control_changes`]). Kept only in a
    /// game with a card whose static ability changes control
    /// ([`crate::Capability::StaticControl`]) or whose ability triggers on a control change
    /// ([`crate::event::EventKind::ControlChanged`]).
    ControlledBy(Seat),
    /// This creature was tapped to convoke the spell named by the link, or the permanent that
    /// spell became as it resolved (see [CR 702.51a]). Written only in a game with a card
    /// that reads [`vellum_card::Objects::Convoked`] ([`crate::Capability::ReadsConvokers`]),
    /// re-pointed when the spell enters the battlefield, and removed when the spell leaves the
    /// stack any other way or at cleanup.
    ///
    /// [CR 702.51a]: https://yawgatog.com/resources/magic-rules/#R70251a
    Convoked(Link<L>),
    /// The modes chosen for a spell on the stack (see CR 601.2b).
    Modes(ModePicks),
    /// The colors of mana spent to cast the spell on the stack, a bit per color in the order
    /// of `vellum_card`'s `ManaColor` (colorless has none), for its effect's
    /// `PaidAmount::ColorsSpent`. Never 0. Written only in a game with a card that reads it
    /// ([`crate::Capability::ColorsSpent`]); a copy of the spell has none.
    ColorsSpent(u8),
    /// Total mana spent to cast the spell or permanent (`PaidAmount::ManaSpent`, `Condition::SpentMana`).
    ManaSpent(L::Count),
    /// Per-color mana spent to cast the spell or permanent (`Condition::SpentMana`). Never 0.
    ColorSpent(ManaColor, L::Count),
    /// This card in a hand was drawn this turn: what "cards drawn this turn" reads
    /// (`vellum_card`'s `Objects::DrawnThisTurn`). Written as a card is drawn, only in a game
    /// with a card that reads it ([`crate::Capability::DrawnMemo`]), and ended at cleanup or
    /// as the card leaves the hand, after which it is a new object (see CR 400.7) that was
    /// never drawn. A card put into a hand any other way was not drawn (see [CR 121.1]): "A
    /// player draws a card by putting the top card of their library into their hand."
    ///
    /// [CR 121.1]: https://yawgatog.com/resources/magic-rules/#R1211
    Drawn,
    /// The card in its owner's hand has an ability on the stack whose cost returned a creature
    /// that was attacking this player, so the ability puts the card onto the battlefield
    /// attacking the same one, as ninjutsu does (see CR 702.49c). Written as the cost is paid,
    /// only in a game with [`crate::Capability::Ninjutsu`]; ends as the card leaves the hand.
    /// A permanent spell cast for its sneak cost remembers it too, on the stack, so it enters
    /// attacking the same one (see CR 702.190b), in a game with
    /// [`crate::Capability::SneakWindow`]; it ends as the spell leaves the stack.
    CostAttackedPlayer(Seat),
    /// As [`Memo::CostAttackedPlayer`], of a returned creature that was attacking this
    /// planeswalker. It names the planeswalker by a [`Link`], so a planeswalker that has left
    /// the battlefield since is attacked by nothing (see CR 508.4a).
    CostAttackedPlaneswalker(Link<L>),
    /// The permanent used this ability in the current turn. A boast ability activated twice, as an
    /// effect may allow ([`vellum_card::PermanentRule::BoastTwice`]), has two of them.
    AbilityUsedThisTurn(super::AbilityKey<L>),
    /// Statuses of the permanent that no copy effect copies and that end with it, a bit each
    /// ([`ObjectMarks`]), such as "doesn't untap during its controller's next untap step".
    /// Never empty, and at most one on a permanent: a new status joins the one memo
    /// ([`State::mark`]).
    Marks(ObjectMarks),
    /// This creature is paired with the creature the link names, by soulbond. Each creature
    /// of the pair has one, naming the other. They are paired while the link names the
    /// object in its slot now, both are creatures and one player controls both
    /// ([`State::paired_with`]). Written by soulbond as it resolves ([`State::pair`]).
    PairedWith(Link<L>),
    /// This creature is this player's Ring-bearer while that player controls it
    /// ([`State::set_ring_bearer`]). Being a Ring-bearer is no copiable value (see
    /// CR 701.54b), and the state-based checks end it once another player controls the
    /// creature ([`State::end_lost_ring_bearers`]).
    RingBearer(Seat),
    /// This battle's protector. No rule writes it yet.
    Protector(Seat),
    /// This face-down permanent was manifested or cloaked rather than cast face down, so it
    /// can be turned face up for its mana cost if it is a creature card. No rule writes it
    /// yet.
    Manifested,
    /// The zone this spell was cast from, kept by the spell only where its face reads it:
    /// rebound's "if this spell was cast from your hand". Aftermath needs none, since its half
    /// is cast only from a graveyard. In a game with a card that asks it of a permanent
    /// ([`vellum_card::Condition::CastFrom`]), every spell keeps it, and so does the permanent
    /// the spell becomes ([`crate::Capability::RemembersCastZone`]).
    CastFrom(Zone),
    /// One card spliced onto this spell: the spell has that card's effects after its own.
    /// One memo for each spliced card, in the order they were spliced.
    Spliced(L::Card),
    /// The number of times this spell's multikicker or squad cost, a cost paid any number of
    /// times, was paid. The count step of casting writes it as the spell is cast; the spell's
    /// copies and the permanent it becomes keep it. Never 0.
    Kicked(L::Count),
    /// The number of creatures this permanent devoured as it entered. Never 0. Written only in a
    /// game with [`crate::Capability::ReadsDevoured`].
    Devoured(L::Count),
    /// The opponent who was promised this spell's gift, kept by the spell and then by the
    /// permanent it becomes. No rule writes it yet.
    GiftTo(Seat),
    /// This permanent activated this ability, one that can be activated only
    /// once, as exhaust and power-up abilities can. The turn does not end it, unlike
    /// [`Memo::AbilityUsedThisTurn`].
    AbilityUsedOnce(super::AbilityKey<L>),
    /// This permanent was chosen to be sacrificed for the emerge cost, or tapped for the
    /// harmonize cost, of the spell the link names, which is being cast (see [CR 702.119c]):
    /// "You choose which permanent to sacrifice as you choose to pay a spell's emerge cost (see
    /// rule 601.2b), and you sacrifice that permanent as you pay the total cost (see rule
    /// 601.2h)." Harmonize's creature is chosen and tapped the same way (see [CR 702.180b]):
    /// "You choose which creature to tap as you choose to pay a spell's harmonize cost (see
    /// rule 601.2b), and then tap that creature as you pay the total cost." Written only in a game with a face that has emerge or harmonize, and gone
    /// when the permanent is sacrificed or the spell leaves the stack.
    ///
    /// [CR 702.119c]: https://yawgatog.com/resources/magic-rules/#R702119c
    /// [CR 702.180b]: https://yawgatog.com/resources/magic-rules/#R702180b
    ReducedWith(Link<L>),
    /// The player who controlled both creatures of a pair when soulbond paired them, on each
    /// of the two beside its [`Memo::PairedWith`]. The pair holds only while both are still
    /// controlled by that player, so a pair whose two creatures change hands together still
    /// ends (see CR 702.95e). Written with the pair ([`State::pair`]).
    PairedUnder(Seat),
    /// This permanent is the source of the continuous effect whose timestamp the bytes hold,
    /// little-endian, one that lasts only while the source stays (`store::Duration`'s
    /// `WhileSourceHere` and `WhileSourceTapped`): leaving the battlefield, untapping or a
    /// control change ends the effect. No rule writes it yet.
    Holds([u8; 2]),
    /// Tribute was paid as this permanent entered: the chosen opponent had it enter with the
    /// +1/+1 counters its tribute ability names (see [CR 702.104b]): "This condition is true
    /// if the opponent chosen as a result of the tribute ability didn't have the creature
    /// enter the battlefield with +1/+1 counters as specified by the creature's tribute
    /// ability." No rule writes it yet.
    ///
    /// [CR 702.104b]: https://yawgatog.com/resources/magic-rules/#R702104b
    TributePaid,
    /// Successful resolutions of one ability of this permanent since the turn began.
    Resolutions(u8, L::Count),
    /// The permanent was dealt damage this turn, including damage from a source with infect.
    Damaged,
    /// The card in a graveyard was discarded by this player this turn: what mayhem asks (see
    /// CR 702.187b). `turn` is the low byte of the number of the turn it was discarded on, so
    /// that the memo stays within the store's room for one; the start of each turn ends the
    /// memos of earlier ones ([`State::forget_used_this_turn`]), so no two turns that share a
    /// byte are ever confused. Written once the card has reached the graveyard, only in a game
    /// with [`crate::Capability::Mayhem`], and ended as the card leaves the graveyard, after
    /// which it is a new object that nobody discarded (see CR 400.7). It names the player
    /// because a card in a shared graveyard has no owner.
    DiscardedOn { turn: u8, by: Seat },
    /// This permanent's modal triggered or activated ability `ability`, by its number
    /// ([`crate::state::TriggeredAbility::number`]), had `mode` chosen for it, where the
    /// ability says "choose one that hasn't been chosen"
    /// ([`vellum_card::ModeCount::ONE_UNCHOSEN`]). One memo for each mode chosen. No rule
    /// defines the words; a mode stays chosen for the object whoever controls it, and an
    /// object that changed zones is a new one with every mode to choose (see [CR 400.7]):
    /// "An object that moves from one zone to another becomes a new object with no memory of,
    /// or relation to, its previous existence."
    ///
    /// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
    ModeChosen { ability: u8, mode: ModeIx },
    /// The card in exile is the last one chosen for the object the link names
    /// ([`vellum_card::Effect::ChooseFor`]), whose "last chosen card" it is while both stay
    /// where they are. An object has one such card ([`State::choose_last`]).
    LastChosenBy(Link<L>),
    /// This permanent was attached to the object the link names as that object left the
    /// battlefield (see [CR 400.7] and see [CR 608.2h]), for
    /// [`vellum_card::Objects::WasAttachedToThis`], and for an ability of this permanent that
    /// names what it is attached to ([`State::departed_host`]). Written only in a game with a
    /// card that reads it ([`crate::Capability::ReadsFormerAttachments`],
    /// [`crate::Capability::ReadsDepartedHost`]), and removed at cleanup. An Aura put into a
    /// graveyard because its host left keeps it there (see CR 400.7f), so an ability that
    /// triggered on the host can find "Aura cards that were attached to it".
    ///
    /// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    WasAttachedTo(Link<L>),
    /// The creature the link names was tapped this turn to pay the cost of this Vehicle's crew
    /// ability (see [CR 702.122b]). Written only in a game with a card that reads
    /// [`vellum_card::Filter::CrewedByThisThisTurn`] ([`crate::Capability::ReadsCrewedBy`]),
    /// and removed at cleanup or when the Vehicle leaves the battlefield.
    ///
    /// [CR 702.122b]: https://yawgatog.com/resources/magic-rules/#R702122b
    CrewedBy(Link<L>),
    /// This player put a lore counter on this Saga this turn, or, of a card in exile, on the Saga
    /// it was exiled with: what [`vellum_card::Condition::PutCounterThisTurn`] reads. The card
    /// remembers it too, because it may be played after the Saga has left. One memo for each
    /// player. Written only in a game with a card that asks ([`crate::Capability::LorePutBy`]),
    /// and ended as the next turn begins.
    LorePutBy(Seat),
    /// The kinds of spell this spell was the first and the second of that its caster cast
    /// this turn, as bits of `Count::SpellKindsCast`. Written as it becomes cast (see
    /// [CR 601.2i]), only in a game with a card that asks.
    ///
    /// [CR 601.2i]: https://yawgatog.com/resources/magic-rules/#R6012i
    CastRank(L::Count, L::Count),
    /// The player who cast the spell this permanent was, and the kinds of which that spell was
    /// the first, which may be none. Ends as the next turn begins. Written only in a game with a
    /// card that asks either.
    CastThisTurn(Seat, L::Count),
    /// The player under whose control this permanent entered, and the kinds of which it was
    /// the first to enter this turn. Ends as the next turn begins.
    FirstEntry(Seat, L::Count),
    /// [`Memo::ModeChosen`] for an ability that says "choose one that hasn't been chosen this
    /// turn" ([`vellum_card::ModeCount::ONE_UNCHOSEN_THIS_TURN`]): it ends as the next turn
    /// begins ([`State::forget_used_this_turn`]).
    ModeChosenThisTurn { ability: u8, mode: ModeIx },
    /// The face of the Room this permanent is under a copy effect, which says which of its doors
    /// are unlocked: the face it has again as the effect ends. The designations are the
    /// permanent's own, whatever it copies (see [CR 709.5b]). Only a permanent whose own card is
    /// a Room, and that is a copy, has one.
    ///
    /// [CR 709.5b]: https://yawgatog.com/resources/magic-rules/#R7095b
    Doors(vellum_card::FaceIx),
    /// Which of the conditions this spell's face asks "as you cast this spell"
    /// ([`vellum_card::Condition::AsCast`]) held as it became cast, a bit each
    /// ([`crate::GameTable::asked_as_cast`]). Never 0. A copy of the spell has none (see
    /// CR 707.10). The permanent a spell becomes has the memo of its spell if an enters ability of
    /// its own asks it.
    HeldAsCast(u8),
    /// This card and the card the link names were put into a graveyard together by one
    /// manifest dread that could manifest neither (see [CR 701.62a]), so an ability that
    /// triggered on it, which records the card the link names, finds this one too
    /// ([`vellum_card::Objects::TriggeredOn`]). Written only in a game with a card that listens
    /// for acts, and removed as the card leaves the graveyard or at cleanup.
    ///
    /// [CR 701.62a]: https://yawgatog.com/resources/magic-rules/#R70162a
    BuriedWith(Link<L>),
    /// This creature was tapped this turn to crew or saddle the permanent the link names (see
    /// [CR 702.171c]), the reverse of [`Memo::CrewedBy`]. Written only in a game with a card that
    /// reads it ([`crate::Capability::ReadsMountedBy`]), and removed at cleanup.
    ///
    /// [CR 702.171c]: https://yawgatog.com/resources/magic-rules/#R702171c
    Mounted(Link<L>),
    /// This permanent became the target of a spell or ability this player controlled this turn,
    /// whoever controlled the permanent then. One memo for each player. Written only in a game
    /// with a card that asks for the first time ([`crate::Capability::TargetedThisTurn`]), and
    /// ended as the next turn begins.
    TargetedBy(Seat),
    /// The card was put into the graveyard it is in this turn, from this zone
    /// ([`vellum_card::Filter::PutIntoGraveyardThisTurn`]). It ends as the card leaves the
    /// graveyard, after which it is a new object (see CR 400.7), or as the next turn begins.
    /// Written only in a game with a card that asks
    /// ([`crate::Capability::ReadsGraveyardArrivals`]).
    PutIntoGraveyardThisTurn(Zone),
    /// The object the link names dealt damage to this permanent this turn
    /// ([`vellum_card::Filter::DealtDamageByThisThisTurn`]). One memo for each source. Written
    /// only in a game with a card that asks ([`crate::Capability::ReadsDamagedBy`]), and ended
    /// as the next turn begins, not at cleanup: a creature may still die in the cleanup step.
    DamagedBy(Link<L>),
    /// The players to whom this permanent dealt combat damage this turn
    /// ([`vellum_card::Players::DealtCombatDamageByThisThisTurn`]). Written only in a game with
    /// a card that asks ([`crate::Capability::ReadsDamagedPlayers`]), and ended as the next turn
    /// begins.
    CombatDamaged(PlayerSet),
    /// The zone this permanent was put onto the battlefield from, other than the stack, kept
    /// only in a game with a card that asks ([`crate::Capability::RemembersEntryZone`]).
    EnteredFrom(Zone),
    /// This ability of the permanent, one that triggers only once or twice each turn, triggered
    /// once this turn, or one that counts its activations was activated: one memo for each time. The ability is named by the card it is printed on
    /// and its number there ([`vellum_card::FaceAbility::number`]), which tells apart abilities
    /// that two cards grant and does not change as other grants come and go. An ability that
    /// another object grants is noted with that object instead ([`State::note_grant_triggered`]). An entry of the
    /// store has no room for a count beside the two.
    AbilityTriggered { card: L::Card, ability: u8 },
    /// An effect turned this permanent face down on the battlefield
    /// ([`State::turn_face_down`]) or returned it to the battlefield face down. It was neither manifested nor cast face down as it is now, so
    /// it can't be turned face up for its mana cost (see CR 701.40a), and how it came to be face
    /// down says nothing of its card. It stays after the permanent is turned face up again,
    /// when nothing reads it.
    TurnedFaceDown,
    /// How much of the mana spent to cast the spell or permanent was made by a permanent of the
    /// subtype or card type whose mark has this number ([`crate::GameTable::mana_marks`]), for
    /// `PaidAmount::ManaSpentFrom` and `PaidAmount::ManaSpentFromType`. Never 0. Written only in a game with a card that reads it
    /// ([`crate::Capability::MarksMana`]); a copy of the spell has none.
    ManaSpentFrom(u8, L::Count),
    /// The creature type a player secretly chose for this permanent, by the game's number for it
    /// ([`ChosenValue::CreatureType`]), and who chose it
    /// ([`vellum_card::ChoiceEffect::ChooseSecretly`]). Only that player knows the type
    /// ([`State::secret_choice`]), and only an ability of the permanent they activate reads it
    /// (see [CR 607.2d]): "The second ability refers only to a choice made as a result of the
    /// first ability." It is no copiable value, so a copy has none until it chooses.
    ///
    /// [CR 607.2d]: https://yawgatog.com/resources/magic-rules/#R6072d
    SecretChoice { number: u8, by: Seat },
    /// A player who controlled this spell on the stack as another player gained control of it, one
    /// memo for each time, in turn: the first is who cast it, or put the copy there. They say
    /// whether its controller cast it ([`State::spell_taken_from`]) and whom it returns to if its
    /// controller leaves the game (see [CR 800.4a]): "any effects which give that player control
    /// of any objects or players end". Written by [`State::take_spell`], and they end as the
    /// spell leaves the stack. The permanent that a spell cast by one player becomes under
    /// another's control keeps the caster in one, in a game with
    /// [`crate::Capability::RemembersCast`] ([`State::was_cast_by_anyone`]).
    ///
    /// [CR 800.4a]: https://yawgatog.com/resources/magic-rules/#R8004a
    SpellTakenFrom(Seat),
    /// The kinds of creature that crewed this Vehicle this turn, one bit for each filter a card
    /// asks about ([`crate::trackers::Tallies::crewer_filters`]) that accepted a creature as it
    /// was tapped for the cost (see [CR 702.122c]). Written only in a game with a card that asks
    /// ([`crate::Capability::ReadsCrewerKinds`]), and removed at cleanup.
    ///
    /// [CR 702.122c]: https://yawgatog.com/resources/magic-rules/#R702122c
    CrewedByKinds(L::Count),
    /// Every target chosen for this instant or sorcery spell is the object the link names (see
    /// [CR 115.9c]). Written as the spell starts to resolve, only in a game with a card that asks
    /// ([`crate::Capability::ReadsSoleTargets`]), and ended as it leaves the stack.
    ///
    /// [CR 115.9c]: https://yawgatog.com/resources/magic-rules/#R1159c
    SoleTarget(Link<L>),
    /// This card in exile was exiled to pay the cost of a craft ability (see CR 702.167c),
    /// beside the [`Memo::ExiledWith`] that names the permanent.
    CraftMaterial,
    /// How much damage this permanent was dealt this turn, never 0
    /// ([`vellum_card::Amount::DamageTakenThisTurn`]): only with
    /// [`crate::Capability::ReadsDamageTaken`], and ended as the next turn begins.
    DamageTaken(L::Count),
    /// How many of the Phyrexian symbols of this spell's cost its player paid 2 life each for as
    /// they cast it (see [CR 107.4f]), which compleated reads as the permanent enters
    /// ([`vellum_card::Rewrite::Compleated`]). Never 0, and only with
    /// [`crate::Capability::Compleated`]. A copy of the spell was not cast (see [CR 707.10]).
    ///
    /// [CR 107.4f]: https://yawgatog.com/resources/magic-rules/#R1074f
    /// [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
    PhyrexianLife(u8),
    /// This creature was blocking the attacking creature the link names as that creature left
    /// the battlefield ([`vellum_card::Filter::InCombatWith`]; see [CR 608.2h]): "if it's no
    /// longer in that zone ... the effect uses the object's last known information." Only with
    /// [`crate::Capability::ReadsBlocks`], and removed at cleanup.
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    WasBlocking(Link<L>),
    /// This creature was blocked by the creature the link names as that creature left the
    /// battlefield, kept as [`Memo::WasBlocking`] is.
    WasBlockedBy(Link<L>),
    /// An object of the kind the question with this number asks about
    /// ([`crate::trackers::Tallies::met`]) damaged this permanent this turn, or was in a
    /// declared block with it, or the permanent entered this turn: an answer for each of these players as the question's "you",
    /// never nobody ([`State::note_met`]). It ends as the next turn begins.
    Met(PlayerSet, u8),
    /// The creature type with this number was noted for this permanent
    /// ([`vellum_card::ChoiceEffect::NoteUnnotedCreatureType`]), one memo for each. A copy has none.
    /// Each type that no card of the game names has the number [`crate::chosen::ANOTHER`].
    NotedType(u8),
    /// The creature was declared as an attacker attacking a battle this turn
    /// ([`State::note_attacked_battle`]). The layers read it. Written only in a game with
    /// [`crate::Capability::AttackedBattle`], and ended as the next turn begins.
    AttackedBattle,
    /// Dealt noncombat damage this turn: only with [`crate::Capability::NoncombatDamaged`].
    NoncombatDamaged,
    /// How much, never 0, a [`vellum_card::Amount::AsCast`] of this spell's face was, by its bit
    /// ([`crate::GameTable::asked_as_cast`]). The spell alone has it, never the
    /// permanent it becomes.
    AmountAsCast(u8, L::Count),
    /// An ability this player controlled exiled the card: only with [`crate::Capability::ReadsExilers`].
    ExiledBy(Seat),
    /// The object the link names chose this permanent as it entered (see CR 607.2d), for
    /// [`vellum_card::Objects::ChosenPermanent`], one memo for each that did.
    ChosenAsEntered(Link<L>),
    /// How many creatures convoked the spell, or the spell that became the permanent
    /// (see [CR 702.51a]), for a count of [`vellum_card::Objects::Convoked`]. Never 0. Each
    /// creature has its own [`Memo::Convoked`], which ends as it leaves the battlefield, so this
    /// also counts those that have left. Written only in a game with
    /// [`crate::Capability::ReadsConvokers`]; a copy of the spell has the original's.
    ///
    /// [CR 702.51a]: https://yawgatog.com/resources/magic-rules/#R70251a
    ConvokedBy(L::Count),
    /// The last life total noted for this permanent. A copy starts with no note.
    NotedLife(super::PackedLife<L::Life>),
    /// The physical face of a double-faced permanent under a copy effect (see CR 701.27c).
    FaceUnderCopy(vellum_card::FaceIx),
    /// The permanent phased out until this one leaves the battlefield, which phases it in at once
    /// ([`State::phase_in`]). Until then the untap step doesn't phase it in. The source may
    /// itself be phased out, and the permanent then waits on, since that is no leaving
    /// (see CR 702.26d). It names one object ([`Link`]), and may name the permanent itself.
    PhasedOutUntil(Link<L>),
    /// The effect that exiled this card created this token for it, one memo for each token. The
    /// ability that effect gave the token names the card "the exiled card", and an ability the
    /// token copied, which would name what the token itself exiled, does not
    /// (see [CR 607.5]). It names one object, as [`Memo::ExiledWith`] does.
    ///
    /// [CR 607.5]: https://yawgatog.com/resources/magic-rules/#R6075
    ExiledFor(Link<L>),
    /// The players this permanent attacked this turn, and how many times, never 0, it was declared
    /// as an attacker ([`State::count_attack`]). The layers read the number. Only with
    /// [`crate::Capability::RemembersAttacks`], and ended as the next turn begins.
    Attacks(PlayerSet, L::Count),
    /// How many times a mutating creature spell has merged with this permanent
    /// ([`State::times_mutated`]). Never 0. A token that is a copy of it has none.
    Mutated(L::Count),
    /// The card was put into the graveyard it is in during the combat phase in progress
    /// ([`vellum_card::Filter::PutIntoGraveyardThisCombat`]). It ends as the card leaves the
    /// graveyard, after which it is a new object (see CR 400.7), or as that phase ends. Written
    /// only in a game with a card that asks ([`crate::Capability::ReadsCombatArrivals`]).
    PutIntoGraveyardThisCombat,
    /// The creature was declared as a blocker this turn ([`vellum_card::Filter::BlockedThisTurn`]).
    /// Written only in a game with a card that asks ([`crate::Capability::ReadsBlockedThisTurn`]),
    /// and ended as the next turn begins. It is no [`crate::trackers::Tracker`], since each of
    /// those makes the state of every game larger.
    BlockedThisTurn,
    /// The permanent the link names gave its controller this emblem as it entered, and the emblem
    /// speaks of the cards exiled with that permanent ([`State::exiled_with_giver`]).
    EmblemOf(Link<L>),
    /// This object attacked or blocked by declaration this combat. A zone change ends the memo.
    DeclaredThisCombat,
    /// The players allowed to examine this card in exile (see [CR 406.3]). A player who
    /// remembers its identity from a previous zone need not have that permission.
    ///
    /// [CR 406.3]: https://yawgatog.com/resources/magic-rules/#R4063
    ExileViewers(PlayerSet),
    /// The linked permanent blocked this attacker this combat, though it may have left it since.
    BlockedEarlierBy(Link<L>),
    /// The card was exiled face down in the same event as the card the link names, itself for the
    /// first of them (see CR 406.4). Kept while it stays in exile, only in a game with a card that
    /// asks ([`crate::Capability::ProcessesExiled`]).
    ExiledFaceDownWith(Link<L>),
    /// The permanent whose ability will return this spell's card if the replacement
    /// exiles it as it resolves (see CR 603.7e). Ends when the spell leaves the stack.
    ReturnSource(Link<L>),
    /// Dealt combat damage to a creature this turn: only with [`crate::Capability::CombatDamagedCreature`].
    CombatDamagedCreature,
    /// The keywords, but for each "hexproof from [quality]", of the creature cards that the delve
    /// of the spell exiled, or of the spell that became the permanent
    /// ([`vellum_card::LentFrom::DelvePayment`]). Written only for a spell whose face reads them,
    /// and packed so that an entry keeps its size ([`super::delved`]). Never empty.
    DelvedKeywords([u8; 2]),
    /// Each "hexproof from [quality]" of those cards, packed likewise. Never empty.
    DelvedHexproof([u8; 2]),
    /// [`Memo::FirstEntry`] of the turn before this one, kept only in a game with a card that asks
    /// about last turn ([`State::age_first_entries`]). Ends as the next turn begins.
    FirstEntryLastTurn(Seat, L::Count),
    /// The card in exile is encoded on the permanent the link names (see [CR 702.99b]). It stays so
    /// "even if it changes controller or stops being a creature, as long as it remains on the
    /// battlefield" (see [CR 702.99c]), and is encoded on nothing once that permanent has left.
    /// Written only in a game with [`crate::Capability::HasCipher`].
    ///
    /// [CR 702.99b]: https://yawgatog.com/resources/magic-rules/#R70299b
    /// [CR 702.99c]: https://yawgatog.com/resources/magic-rules/#R70299c
    EncodedOn(Link<L>),
    /// The token was created by an ability of the object the link names, or is a copy of a token
    /// that was, and an ability of the token refers to that object by name
    /// ([`vellum_card::Objects::Creator`], [`State::created_by`]). It names one object ([`Link`]),
    /// so a new object in the same slot (see CR 400.7) is never taken for the creator. Written
    /// only for a permanent whose face has such an ability.
    CreatedBy(Link<L>),
    /// This spell was the nth spell cast this turn by any player, and the nth by its caster. Never
    /// 0. Written as it becomes cast (see CR 601.2i), only in a game with
    /// [`crate::Capability::RemembersCastOrdinal`].
    CastOrdinal(L::Count, L::Count),
    /// This player activated one more loyalty ability of the permanent this turn than the rules
    /// allow (see CR 606.3), as an effect lets them
    /// ([`vellum_card::Governed::ExtraLoyaltyActivations`]). One memo for each such activation ([`State::note_extra_loyalty`]). Written only in a game with
    /// such an effect, and ended as the next turn begins.
    LoyaltyExtra(Seat),
    /// Of what this permanent devoured as it entered, the number that the filter of its face's
    /// [`vellum_card::Amount::DevouredMatching`] accepted. Never 0.
    DevouredMatching(L::Count),
    /// The players who have ended no turn since this permanent entered the battlefield, never
    /// nobody: for each of them it "entered since your last turn ended"
    /// ([`vellum_card::Filter::EnteredSinceYourLastTurnEnded`]), as it also does for a player who has not
    /// ended a turn this game. Written as the permanent enters, only in a game with a card that
    /// asks ([`crate::Capability::ReadsEntriesSinceTurn`]). Each player leaves the set as their
    /// turn ends, and the memo ends with the last of them ([`State::note_turn_ended`]).
    EnteredSinceTurnOf(PlayerSet),
    /// The card in exile haunts the permanent the link names (see [CR 702.55b]).
    /// Written only in a game with [`crate::Capability::Haunts`].
    ///
    /// [CR 702.55b]: https://yawgatog.com/resources/magic-rules/#R70255b
    Haunts(Link<L>),
    /// The permanent came under its current controller's control this turn
    /// ([`vellum_card::Condition::CameUnderControlThisTurn`]). Written only in a game with
    /// [`crate::Capability::ReadsControlTurn`], and ended as the next turn begins.
    CameUnderControlThisTurn,
    /// The player linked to this permanent by its ability.
    LinkedPlayer(Seat),
    /// The players since whose last upkeep ended this creature was declared as an attacker or
    /// blocker (see CR 508.4, see CR 509.1g). Only written with [`crate::Capability::AttackedOrBlockedSinceUpkeep`].
    AttackedOrBlockedSinceUpkeep(PlayerSet),
    /// Extra mana paid as an additional cost for additional counters on the entering permanent.
    PaidCounters(vellum_card::CounterKind, L::Count),
    /// Times a granted replicate cost was paid for one instance on the spell, with the permanent
    /// that gives the instance, or `None` for one that an emblem or a resolved effect gives. A slot
    /// names it, since an entry has no room for a [`Link`] beside the count: the slot is not used
    /// again while the memo names it.
    GrantedReplicate(L::Count, Option<L::Slot>),
    /// This creature and the linked one were in a block with each other this turn.
    InBlockThisTurnWith(Link<L>),
    /// How many of the Phyrexian symbols that the spell's granted replicate costs repeat are paid
    /// with 2 life each (see CR 107.4f), never 0. Those of its own mana cost are in
    /// [`crate::state::Casting::phyrexian_life`].
    GrantedReplicateLife(u8),
    /// How many of the payments in [`Memo::GrantedReplicate`] are of the written cost of this rule
    /// change ([`vellum_card::Governed::GrantReplicateCost`]), those of every permanent that makes it
    /// together. The rest are of the spell's mana cost.
    GrantedReplicateCost(crate::rule_changes::RuleId, L::Count),
    /// The permanent was assimilated by an ability of this object, whose other abilities refer to
    /// it ([`vellum_card::Objects::AssimilatedWithThis`], see CR 701.72c). A permanent remembers
    /// each object that assimilated it. Written only in a game with
    /// [`crate::Capability::NamesAssimilated`].
    AssimilatedWith(Link<L>),
    /// This player exiled the card this turn, by an instruction that links it to the source of its
    /// ability. It ends as the card leaves exile or as the next turn begins. Written only with
    /// [`crate::Capability::ReadsExiledThisTurn`].
    ExiledThisTurnBy(Seat),
    /// The types of mana noted for this permanent last
    /// ([`vellum_card::KeywordEffect::NoteManaSpent`]), a bit for each
    /// [`vellum_card::ManaColor`], never none. A copy has no note.
    NotedMana(u8),
    /// The sector its controller assigned a creature to ([`State::sector_of`]), a designation
    /// that no copy effect copies (see CR 702.158b). It stays through every change of the
    /// creature's characteristics and controller, and ends with the object or once nothing with
    /// space sculptor is left ([`State::forget_sectors`]).
    Sector(Sector),
    /// The permanent has dealt combat damage since it became the object it is
    /// ([`vellum_card::Filter::HasDealtCombatDamage`]), until it leaves the battlefield. The layers
    /// read it. [`ObjectMarks`] has no bit left for it. Written only in a game with
    /// [`crate::Capability::ReadsDealtCombatDamage`].
    DealtCombatDamage,
    /// This creature was tapped this turn to pay the crew cost of the Vehicle the link names (see
    /// [CR 702.122b]), and not a saddle cost, which [`Memo::Mounted`] counts too. Written only in a
    /// game with a card that reads it ([`crate::Capability::ReadsCrewOfThis`]), and removed at cleanup.
    ///
    /// [CR 702.122b]: https://yawgatog.com/resources/magic-rules/#R702122b
    Crewed(Link<L>),
    /// Whom this permanent attacked in the current and the last combat of this player's turns, never
    /// neither. It outlasts the turn, and a permanent has one for each player under whose control
    /// it attacked. Written only in a game with [`crate::Capability::RemembersCombats`].
    RecentAttacks(Seat, super::RecentAttacks),
    /// The permanent has the supertype world, and got it after those with a lower number and at
    /// the same time as those with the same one ([`State::rank_worlds`]). Written only in a game
    /// with [`crate::Capability::WorldRule`], and ended once it has lost the supertype. A `u16` as
    /// bytes, so that an entry keeps its size.
    WorldRank([u8; 2]),
    /// Dealt damage to another creature this turn: only with
    /// [`crate::Capability::DamagedAnotherCreature`].
    DamagedAnotherCreature,
    /// The card in a graveyard was put there by this player while surveilling this turn
    /// ([`vellum_card::GraveArrival::Surveilled`]). Ends when the card leaves the graveyard
    /// (see CR 400.7) or as the next turn begins. Written only with
    /// [`crate::Capability::ReadsSurveilledGraveyard`].
    SurveilledBy(Seat),
    /// The card in exile is linked to the permanent the link names and grants it a combat-damage
    /// copy-and-cast trigger (`vellum_card::designations::EXILED_COMBAT_CAST`).
    ExiledCombatCast(Link<L>),
    /// The opponent `by` secretly chose for this permanent
    /// ([`vellum_card::ChoiceEffect::RememberOpponentSecretly`]): as [`Memo::SecretChoice`], for a
    /// player ([`State::secret_opponent`]).
    SecretOpponent { chosen: Seat, by: Seat },
    /// The number that abilities of this spell have kept for it: how many permanents they
    /// sacrificed ([`vellum_card::KeywordEffect::RememberSacrificedOnSpell`]) or an amount they
    /// noted ([`vellum_card::KeywordEffect::NoteNumberOnSpell`]). Never 0. The spell alone has it:
    /// a copy of the spell and the permanent it becomes have none.
    NumberForSpell(L::Count),
    /// An object whose ability lets a player exile this spell as it resolves, linked to that
    /// object (`vellum_card`'s `StackEffect::MayExileLinkedAsResolves`), one memo for each. Ends when
    /// the spell leaves the stack.
    ExileOfferedBy(Link<L>),
    /// The player whom an effect lets exile this spell as it resolves (`vellum_card`'s
    /// `StackEffect::MayExileLinkedAsResolves`), linked to each object the spell remembers for it
    /// ([`Memo::ExileOfferedBy`]). Ends when the spell leaves the stack.
    ExileOfferedTo(Seat),
    /// An ability of the object the link names has this spell exiled as it resolves and linked to
    /// that object ([`vellum_card::KeywordEffect::ExileOnResolve`]). A spell remembers each such
    /// object. Ends when the spell leaves the stack.
    ExilesAsResolves(Link<L>),
    /// The card in a graveyard was milled this turn ([`vellum_card::GraveArrival::Milled`]). Ends when
    /// the card leaves the graveyard (see CR 400.7) or as the next turn begins. Written only with
    /// [`crate::Capability::ReadsMilledGraveyard`].
    MilledThisTurn,
    /// "Tap that creature as it phases in this way", of a permanent that another keeps phased out
    /// ([`Memo::PhasedOutUntil`]). It ends with that memo.
    PhasesInTapped,
    /// The "left" or "right" pile this creature was put into, or the label chosen for this attacker
    /// ([`vellum_card::LeftRight`]), one for each division. It ends with the combat.
    LeftRight(super::PileMark),
    /// How much mana of the type the permanent noted last, never 0
    /// ([`vellum_card::KeywordEffect::NoteManaAmountSpent`]). A copy has no note.
    NotedManaOf(ManaColor, L::Count),
    /// The card that an ability of the permanent exiled last, as it was in exile
    /// ([`vellum_card::AlsoPays::LastExiledWithThis`]). Written only for a permanent whose mana pays
    /// for that card alone. The link stays when the card leaves exile, and then names no object.
    LastExiled(Link<L>),
    /// The toughness, as it last existed on the battlefield (see CR 608.2h), of the creature
    /// sacrificed to pay this spell's emerge cost, or of the spell that became this permanent
    /// ([`vellum_card::PaidAmount::EmergeToughness`]; see CR 702.119a). Never 0: a creature of 0 or
    /// less toughness leaves none, and [`vellum_card::CastingKind::Emerge`] says whether the cost
    /// was paid. A copy of the spell has it too ([`State::copy_what_paid`]). Written only with
    /// [`crate::Capability::ReadsEmergeToughness`].
    EmergeToughness(L::Count),
    /// A creature that convoked this spell and has left the battlefield since ([`State::keep_convoker`]),
    /// one memo for each. Written only with [`crate::Capability::ReadsDepartedConvokers`].
    ConvokerLeft(Link<L>),
    /// The life its controller paid for this permanent as it entered (`vellum_card`'s
    /// `Rewrite::PayLifeAsEnters`). It is no copiable value (see CR 707.2): a permanent that becomes a
    /// copy of this one paid nothing, and has none.
    EntryLifePaid(super::PackedLife<L::Life>),
    /// The players this permanent has dealt damage to this game, in combat or not and whoever
    /// controlled it then. Ends as it leaves the battlefield (see CR 400.7). Written only with
    /// [`crate::Capability::ReadsDamagedThisGame`].
    DamagedPlayers(PlayerSet),
    /// The object the link names has dealt this planeswalker damage this game. A planeswalker has one
    /// for each such object. Ends as the planeswalker leaves the battlefield. Written only with
    /// [`crate::Capability::ReadsDamagedThisGame`].
    DamagedThisGameBy(Link<L>),
    /// In which of the current and the last turn of this player the permanent was declared as an
    /// attacker, never neither. A permanent has one for each player it attacked for. Written only
    /// with [`crate::Capability::RemembersLastTurnsAttackers`].
    TurnsAttacked(Seat, super::TurnsAttacked),
    /// A spell or ability this player controlled exiled the card. Written only with
    /// [`crate::Capability::ReadsWhoExiled`]. [`Memo::ExiledBy`] is for abilities alone.
    MadeExiledBy(Seat),
    /// This card in exile was exiled by an ability of this card, beside the [`Memo::ExiledWith`] or
    /// [`Memo::ExiledUntil`] that names the permanent. The two cards differ where the permanent had
    /// the ability from another card, and "the exiled card" of each card's abilities is then
    /// another one (see CR 607.5). Written only with [`crate::Capability::LendsAbilities`].
    ExiledByAbilityOf(L::Card),
    /// The last cast of this card, a spell with assist, was undone because the player chosen to help
    /// paid too little for its caster to pay the rest (see CR 734.1): how much mana the caster could
    /// pay with then, or 255 for more. It ends as any player passes priority
    /// ([`State::forget_undone_assists`]). Written only with [`crate::Capability::Assist`].
    AssistUndone(u8),
    /// How many permanents other permanents' static abilities add to the cost of this spell, never 0
    /// ([`vellum_card::SpellCost::PartPerSymbol`]): the number counted as its total cost was found
    /// (see CR 601.2f). The spell alone has it, and a copy has none.
    AddedParts(u8),
    /// The number of times the caster of this spell paid its nth cost that may be paid any number of
    /// times ([`vellum_card::CastingOption::Repeated`]), counted from 0. Written as the number is
    /// announced (see CR 601.2b), and never 0. A copy of the spell keeps it (see CR 707.10).
    TimesPaid(u8, L::Count),
    /// The player who put this permanent onto the battlefield, where that is not the player it
    /// entered under the control of. Written only with [`crate::Capability::NotesPutters`].
    PutOntoBattlefieldBy(Seat),
    /// An ability of this object put a counter on the permanent, and has removed none of that kind
    /// since ([`vellum_card::Objects::NotedByThisStill`]). A permanent remembers each object that
    /// did. It outlives that object, and ends as the permanent leaves the battlefield. Written only
    /// in a game with [`crate::Capability::LinksCountersPut`].
    CounterPutBy(Link<L>),
    /// This player spent this much mana to cast this spell, whose caster chose them for assist (see CR
    /// 702.132a). Only the spell keeps it. Written only with [`crate::Capability::Assist`].
    AssistedBy(Seat, u8),
    /// The card whose name an effect noted as it put this permanent onto the battlefield
    /// ([`vellum_card::FaceDownEffect::PutFaceDownWithNotedName`]). It is no copiable value (see CR
    /// 707.2), so a copy has none. Ends as the permanent leaves (see CR 400.7).
    NotedCardName(L::Card),
    /// An effect of a spell or ability this player controlled exiles the permanent instead of its
    /// leaving some other way ([`crate::State::note_who_exiles_instead`]). It ends as the permanent
    /// leaves the battlefield. Written only in a game where something triggers on objects put into
    /// exile.
    ExilesInsteadFor(Seat),
    /// The players since whose last upkeep this creature blocked or became blocked (see CR 509.1g,
    /// see CR 509.1h). Only written with [`crate::Capability::InBlockSinceUpkeep`].
    InBlockSinceUpkeep(PlayerSet),
    /// This permanent was chosen and tapped this turn to pay the cost of an activated ability of the
    /// object the link names, one memo for each such object. Written only with
    /// [`crate::Capability::ReadsTappedToPay`], and removed at cleanup.
    TappedToPayFor(Link<L>),
    /// The creature that this card in a graveyard was died this turn, and the object the link names had
    /// dealt damage to it this turn ([`vellum_card::Objects::DiedThisTurnDamagedByThis`]). One memo for
    /// each such object, taken from the creature's [`Memo::DamagedBy`] as it died. Written only with
    /// [`crate::Capability::NamesDamagedDead`], and ended as the next turn begins, as those are.
    DiedDamagedBy(Link<L>),
    /// The card has an Astrotorium back, and is kept here ([`crate::attractions`]). It is the
    /// card's own: it stays through every zone change until the card leaves the game with its
    /// owner, and a copy has none. Written only in a game with an Attraction deck.
    Attraction(AttractionPlace),
    /// The owner of this card exiled it before the game, for a card of theirs with this card's name
    /// ([`vellum_card::Drafting::ExileBeforeShuffle`]). Nobody else can, so the owner says who did.
    ExiledBeforeShuffle(L::Card),
    /// A result stored on this permanent: the faces of the die rolled and its final result (see
    /// CR 706.8a), one memo for each die in the order of its place ([`State::stored_dice`]). A copy
    /// has none, and they end as the permanent leaves.
    StoredDie(u8, L::Pt),
    /// How many counters of the kind were on the permanent this card in exile was, never 0, as the
    /// effect that exiled it noted ([`vellum_card::Bring::ExileNoting`]). One memo for each kind. It
    /// ends as the card leaves exile (see CR 400.7), and is written only by that instruction.
    NotedCounters(vellum_card::CounterKind, L::Count),
    /// This card in a hand is the last one its owner drew this turn
    /// ([`vellum_card::Filter::LastCardDrawnThisTurn`]). A later draw ends it, and so do cleanup
    /// and the card's leaving the hand. Written only with [`crate::Capability::ReadsLastDrawn`].
    LastDrawn,
    /// The player who put this permanent onto the battlefield still has to sacrifice this many
    /// permanents for it, each one that the [`vellum_card::Rewrite::ThenSacrifice`] of this card
    /// accepts. It lasts until the instruction that put the permanent there is done
    /// ([`State::take_owed_sacrifices`]). Written only with [`crate::Capability::OwesSacrifices`].
    OwesSacrifice(L::Card, L::Count),
    /// The cost of an ability of the object the link names sacrificed this card and that object
    /// together, so the ability finds the card in its graveyard
    /// ([`vellum_card::Objects::Paid`]). The object's own card remembers it too. It ends as the
    /// card leaves the graveyard or at cleanup.
    SacrificedWith(Link<L>),
    /// This instant or sorcery spell targets the object the link names, one memo for each.
    /// Written as the spell starts to resolve, for its stack entry is gone by the time it deals
    /// damage, only in a game with a card that asks
    /// ([`crate::Capability::ReadsResolvingTargets`]), and ended as it leaves the stack.
    ResolvingTarget(Link<L>),
    /// The permanent phased out until this player rolls this number or less while rolling to visit
    /// their Attractions, which phases it in at once ([`State::phase_in`]). Until then the untap step
    /// doesn't phase it in (see CR 610.4a), whatever became of what phased it out. It ends as the
    /// permanent phases in for any reason.
    PhasedOutUntilRoll(Seat, u8),
    /// An ability of this object phased the permanent out ([`State::note_phased_out_with`]). The
    /// permanent keeps it as it phases in, since it is still the same object (see CR 702.26d). Written
    /// only in a game that asks ([`crate::Capability::ReadsPhasedOutWith`]).
    PhasedOutWith(Link<L>),
}
