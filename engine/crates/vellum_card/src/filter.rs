//! `Filter`: the predicates targets and affected sets are written in.

use crate::ChosenKind;
use crate::ability::CommanderKeyword;
use crate::characteristics::{Keywords, Supertypes, Types};
use crate::counter::CounterKind;
use crate::effect::{Players, Recipients};
use crate::ids::Zone;
use crate::words::{ColorWords, SubtypeWord};

/// A predicate over objects. Evaluating one is a pass over a candidate set; the hot ones
/// become ANDs over per-slot attribute bitboards as the cards that need them arrive.
///
/// A permanent's characteristics and controller are its derived ones, after continuous
/// effects; elsewhere they are the face's.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Filter {
    Any,
    /// Has at least one of these card types.
    Types(Types),
    Supertypes(Supertypes),
    /// Has all of these keyword abilities.
    Keywords(Keywords),
    /// Has this subtype: "Aura", "a Mountain". The word is read through the text changes of
    /// the object the filter is printed on ([`crate::words`]); [`Filter::Subtype`] builds it.
    SubtypeWord(SubtypeWord),
    /// Is one of these colors, read as [`Filter::SubtypeWord`]'s word is; [`Filter::Colors`] builds it.
    ColorWords(ColorWords),
    /// Has no color ([CR 105.2c]): "A colorless object has no color." Read of the object's
    /// colors after characteristic-defining abilities and effects, so a card with devoid is
    /// colorless and a colorless card an effect made blue is not: "colorless Eldrazi spells".
    ///
    /// [CR 105.2c]: https://yawgatog.com/resources/magic-rules/#R1052c
    Colorless,
    /// Has one or more colors ([CR 105.2]): "An object can be one or more of the five colors,
    /// or it can be no color at all." Read as [`Filter::Colorless`] is: "colored spell".
    ///
    /// [CR 105.2]: https://yawgatog.com/resources/magic-rules/#R1052
    Colored,
    /// "That's one or more of the colors chosen as you drafted cards named [this card]"
    /// (Regicide): the colors the game's setup notes for the player who is "you", which are
    /// none in a game with no draft. [Rules](identity_docs#noted-in-draft).
    ColorNotedInDraft(&'static str),
    /// "Of a type you noted for cards named [this card]" (Paliano Vanguard): one or more of the
    /// creature types the game's setup notes for the player who is "you", which are none in a
    /// game with no draft. [Rules](identity_docs#noted-type).
    CreatureTypeNotedInDraft(&'static str),
    /// "With two or more creature types": it has at least this many (see CR 205.3m). A changeling has
    /// all of them (see CR 702.73a).
    CreatureTypeCountAtLeast(u8),
    /// "With a name noted as you drafted cards with this name" (Aether Searcher): the names
    /// the game's setup notes for the player who is "you", which are none in a game with no
    /// draft. [Rules](identity_docs#noted-in-draft).
    NameNotedInDraft(&'static str),
    /// Controlled by one of these players, or owned by one off the battlefield and stack.
    /// [Rules](identity_docs#whose).
    Whose(&'static Players),
    /// Owned by one of these players, wherever it is, read as [`Filter::Whose`] is: "creature you
    /// own" ([CR 108.3]): "The owner of a card in the game is the player who started the game with
    /// it in their deck."
    ///
    /// [CR 108.3]: https://yawgatog.com/resources/magic-rules/#R1083
    Owned(&'static Players),
    /// Owned by the player who controls it. [Rules](identity_docs#ownedbycontroller).
    OwnedByController,
    Tapped,
    /// Was declared as an attacker this turn (see CR 508.4).
    AttackedThisTurn,
    /// "That attacked you this turn": declared as an attacker against the player who reads it
    /// ([CR 508.6]), also in an earlier combat, whoever controls it now. An attack on a planeswalker
    /// that player controls doesn't count, and a creature that left and came back has not attacked.
    /// Jabari's Influence.
    ///
    /// [CR 508.6]: https://yawgatog.com/resources/magic-rules/#R5086
    AttackedYouThisTurn,
    /// Was declared as a blocker this turn, even if it has left combat since (see CR 509.1g).
    BlockedThisTurn,
    /// "That could have attacked this turn", the opposite of "creatures that couldn't attack": its
    /// controller could have declared it as an attacker as some declare attackers step of this turn
    /// began (see CR 508.1a). A creature that was tapped or had summoning sickness then, that a
    /// restriction held back, or that a nonactive player controlled couldn't, and in a turn without
    /// that step none could. One with a cost to attack could if its controller could have paid it.
    /// What changes later in the turn doesn't count. Season of the Witch.
    CouldHaveAttackedThisTurn,
    /// Was declared as an attacker or blocker since your last upkeep ended (see CR 508.4, 509.1g).
    AttackedOrBlockedSinceYourLastUpkeep,
    /// Was declared as an attacker in the combat phase in progress, and is the same object still
    /// (see CR 508.4). A creature put onto the battlefield attacking never attacked. It stays true
    /// of one removed from combat, and is false again once the combat phase ends. Tolsimir,
    /// Midnight's Light's "if Tolsimir attacked this combat".
    AttackedThisCombat,
    /// Is an attacker that enlisted a creature this combat ([`crate::Act::Enlists`], CR 702.154c).
    EnlistedThisCombat,
    /// This permanent turned face up this turn ([CR 708.8]): "As a face-down permanent is turned face
    /// up, its copiable values revert to its normal copiable values." Whoever turned it and whether or not a cost was paid. It stays true of one turned
    /// face down since, and a permanent that left and came back is another one. An instant or
    /// sorcery card that was only revealed did not turn face up (see CR 701.40g). Kaust, Eyes of
    /// the Glade.
    ///
    /// [CR 708.8]: https://yawgatog.com/resources/magic-rules/#R7088
    TurnedUpThisTurn,
    /// Was dealt damage this turn, including damage that left no mark.
    DealtDamageThisTurn,
    /// Was dealt noncombat damage this turn (see CR 120.2b, CR 615.6, CR 400.7). Grisly Sigil.
    DealtNoncombatDamageThisTurn,
    /// Is a spell on the stack that was cast. Its negation, among spells, is "that wasn't cast", as
    /// of a copy of a spell ([CR 707.10]): "a copy of a spell isn't cast". A copy that an effect
    /// says to cast was cast. Errant, Street Artist.
    ///
    /// [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
    WasCast,
    /// "[A creature] you cast this turn": a permanent that was a spell you cast this turn, whoever
    /// controls it now. One put onto the battlefield without being cast never was, and a card that
    /// left the battlefield is a new object. Cycle of Life.
    CastThisTurnByYou,
    /// Is a spell on the stack that is a card and no copy ([`represented_by_card`]).
    RepresentedByCard,
    /// Has dealt damage, combat damage or any other, since it became the object it is
    /// ([CR 120.1]): "Objects can deal damage to battles, creatures, planeswalkers, and
    /// players." Its negation is Karakyk Guardian's "it hasn't dealt damage yet". Damage that
    /// was prevented was not dealt (see CR 615.6), and a permanent that left the battlefield
    /// and returned is a new object that has dealt none (see CR 400.7).
    ///
    /// [CR 120.1]: https://yawgatog.com/resources/magic-rules/#R1201
    HasDealtDamage,
    /// [`Filter::HasDealtDamage`] of combat damage alone ([`has_dealt_combat_damage`]).
    HasDealtCombatDamage,
    /// Dealt damage this turn, combat damage or any other, to anything ([CR 120.1]): "An object
    /// that deals damage is the source of that damage." Treacherous Greed's "sacrifice a creature
    /// that dealt damage this turn". Damage that was prevented was not dealt (see CR 615.6). One
    /// that dealt damage under another player's control still did, and one that left and returned
    /// is a new object that has dealt none (see CR 400.7).
    ///
    /// [CR 120.1]: https://yawgatog.com/resources/magic-rules/#R1201
    DealtDamageAsSourceThisTurn,
    /// Has a counter of this kind, or of any with no kind ([`with_counter`], [`with_any_counter`]).
    WithCounter(Option<CounterKind>),
    /// Has this many counters of this kind, or more ([`with_counters_at_least`]).
    CountersAtLeast(CounterKind, u8),
    /// Is a token (see CR 111.1). Not a token is "nontoken".
    Token,
    /// Is a commander, wherever it is. [Rules](identity_docs#commander).
    Commander,
    /// Has this name: "creatures named Wolves of the Hunt"
    /// ([CR 201.2a](https://yawgatog.com/resources/magic-rules/#R2012a)): "Two or more objects
    /// have the same name if they have at least one name in common". A name is a copiable
    /// value ([CR 707.2](https://yawgatog.com/resources/magic-rules/#R7072)), so a copy of a
    /// permanent with the name has it too. A face-down permanent has no name and never passes.
    Named(&'static str),
    /// Has a name in common with one of these objects. [Rules](identity_docs#samenameas).
    SameNameAs(&'static crate::Objects),
    /// [`Filter::SameNameAs`] of the cards spliced onto these spells, even once countered.
    SameNameAsSplicedOnto(&'static crate::Objects),
    /// Some other permanent the inner filter accepts has a name in common with it.
    /// [Rules](identity_docs#sharesnamewithanother).
    SharesNameWithAnother(&'static Filter),
    /// Is one of these objects, which the resolution names. Under [`Filter::Not`] it is Saw's
    /// "a permanent other than that creature or this Equipment". An object that has left is a
    /// new object ([CR 400.7]), so it is none of them. The instructions of a resolving
    /// spell or ability read it ([`Filter::compares_names`]), a static ability reads it of its own
    /// permanent and of what that is attached to ([`crate::Objects::This`],
    /// [`crate::Objects::AttachedTo`]), and a target reads "other" of
    /// [`crate::Objects::This`] in one alternative: "creatures and/or other planeswalkers".
    ///
    /// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
    OneOf(&'static crate::Objects),
    /// A token created with this permanent. [Rules](identity_docs#createdwiththis).
    CreatedWithThis,
    /// Is attached to one of these objects. [Rules](identity_docs#attachedto).
    AttachedTo(&'static crate::Objects),
    /// Is attached to one of these players, as an Aura that enchants a player is
    /// ([CR 303.4b](https://yawgatog.com/resources/magic-rules/#R3034b)): Curse of Surveillance's
    /// "Curses attached to that player". Only the instructions of a resolving spell or ability
    /// read it ([`Filter::compares_names`]).
    AttachedToPlayer(&'static Players),
    /// A permanent of one of these types with the greatest value of this stat among the
    /// permanents of those types its controller controls, or tied for it: Kraven the Hunter's
    /// "a creature an opponent controls with the greatest power among creatures that player
    /// controls". A face-down creature and a token that copies nothing have mana value 0 (see
    /// CR 202.3). A "dies" trigger reads it before the creature moves (see CR 603.10a), so of
    /// creatures that die together, each tied for the greatest passes. An object of none of the
    /// types, or off the battlefield, never does.
    GreatestOfController(Stat, crate::Types),
    /// A permanent of one of these types, controlled by one of these players, with the greatest value
    /// of this stat among all the permanents of those types that those players control together, or
    /// tied for it: Padishah Emperor Shaddam IV's "target creature with the greatest power among
    /// creatures your opponents control". [`Filter::GreatestOfController`] compares each player's own.
    GreatestAmong(Stat, crate::Types, &'static Players),
    /// [`Filter::GreatestOfController`] with the least value instead of the greatest: Witch-king,
    /// Bringer of Ruin's "a creature with the least power among creatures they control". Tied
    /// permanents all pass, so a sacrifice lets their controller choose among them.
    LeastOfController(Stat, crate::Types),
    /// Of the permanents with one of the first types and none of the second ([`with_least`]).
    Least(Stat, crate::Types, crate::Types),
    /// Controlled by a player who controls that many or fewer matching permanents.
    /// [Rules](identity_docs#controllerhasatmost).
    ControllerHasAtMost(u8, &'static Filter),
    /// "Its controller controls a matching permanent": Seasinger's "creature whose controller
    /// controls an Island". It is read as a target is chosen and again as the ability resolves
    /// ([CR 608.2b]). An object off the battlefield passes nothing.
    ///
    /// [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b
    ControllerControls(&'static Filter),
    /// Shares a creature type with a matching permanent, or with either commander in any
    /// zone for [`Filter::YOUR_COMMANDER_CARD`]. Creatures and kindreds share creature types
    /// (see CR 205.3m). One is enough and a changeling has all. The layers don't read it.
    SharesCreatureTypeWith(&'static Filter),
    /// Shares at least one color with some permanent the inner filter accepts, read for the same
    /// "you": Ringsight's "a card that shares a color with a legendary creature you control". A
    /// colorless object shares none (see CR 105.1). The layers don't read it.
    SharesColorWith(&'static Filter),
    /// Shares a color with the top card of "your" library ([`shares_color_with_library_top`]).
    SharesColorWithLibraryTop,
    /// "Shares a color with the most common color among all permanents or a color tied for most
    /// common", counted as [`crate::Condition::MostCommonColor`] counts. A colorless object shares
    /// none ([CR 105.2c]): "A colorless object has no color."
    ///
    /// [CR 105.2c]: https://yawgatog.com/resources/magic-rules/#R1052c
    SharesMostCommonColor,
    /// "Shares a color with the spell most recently cast this turn", whoever cast it and whatever
    /// became of it. Nothing does before the turn's first spell or after a colorless one. A copy
    /// that was not cast isn't one of them (see CR 707.10).
    SharesColorWithLastSpellCast,
    /// "Shares a color with the mana spent on this activation cost": the source of
    /// [`crate::DamageInstruction::PreventDamage`] in an activated ability. Colorless mana has no color, and
    /// no mana was spent on a copy of the ability.
    SharesColorWithActivationMana,
    /// Shares a land type with some permanent the inner filter accepts, read for the same "you":
    /// Hiveheart Shaman's "a basic land card that doesn't share a land type with a land you
    /// control", under [`Filter::Not`]. Every subtype of a land counts, not the basic ones alone
    /// (see CR 205.3i). The layers don't read it, so a static ability can't have it.
    SharesLandTypeWith(&'static Filter),
    /// A spell on the stack that was cast from this zone, whoever's it is: "target spell cast from
    /// a graveyard". A hand holds only its owner's cards (see CR 400.3), so of [`Zone::Hand`] it is
    /// [`Filter::CastFromOwnersHand`]. A copy of a spell wasn't cast (see CR 707.10), and nothing
    /// off the stack passes.
    CastFrom(Zone),
    /// Has a mana value, power or toughness that compares with a number as `cmp` says:
    /// Disdainful Stroke's "spell with mana value 4 or greater", Repeal's "nonland permanent
    /// with mana value X", casualty's "a creature with power N or greater" ([`Stat`],
    /// [`StatValue`]). The snake-case constructors in [`stat`] build the common ones.
    Stat {
        stat: Stat,
        cmp: crate::effect::Comparison,
        value: StatValue,
    },
    /// Its printed mana cost is exactly one of these. [Rules](identity_docs#manacostis).
    ManaCostIs(&'static [crate::mana::ManaCost]),
    /// "With {X} in its mana cost" (see CR 107.3): read of the printed cost, whatever X was.
    ManaCostHasX,
    /// "With {H} in its mana cost": a Phyrexian mana symbol (see CR 107.4f), however it was paid.
    HasPhyrexianMana,
    /// "With one or more [color] mana symbols in its mana cost" ([`Filter::with_mana_symbol`]).
    ManaCostHasColor(ColorWords),
    Not(&'static Filter),
    All(&'static [Filter]),
    AnyOf(&'static [Filter]),
    /// Is in this zone: "in your graveyard", with [`Filter::Whose`] for whose. A filter that
    /// only names objects in a zone needs none, so only an effect that reaches every zone
    /// ([`crate::Objects::Everywhere`]) says one.
    InZone(Zone),
    /// Is attacking now, even if it entered the battlefield so, until it leaves combat.
    Attacking,
    /// Is attacking "you" or a planeswalker "you" control, never a battle you protect (see [CR
    /// 508.1b]): the active player "announces which player, planeswalker, or battle each of the
    /// chosen creatures is attacking." Tomik, Wielder of Law's "if two or more of those creatures
    /// are attacking you and/or planeswalkers you control" counts them. No static ability of a
    /// permanent may ask it, because the layers don't watch who controls the planeswalker.
    ///
    /// [CR 508.1b]: https://yawgatog.com/resources/magic-rules/#R5081b
    AttackingYouOrYourPlaneswalkers,
    /// Is attacking one of these players, never a planeswalker or a battle.
    /// [Rules](event_docs#attackingplayer).
    AttackingPlayer(&'static crate::Players),
    /// Is attacking one of these players or a planeswalker one of them controls, never a battle.
    /// [Rules](event_docs#attackingplayerorplaneswalkers).
    AttackingPlayerOrPlaneswalkers(&'static crate::Players),
    /// Is attacking a player, while the object named is attacking a player too, and a different
    /// one: "Whenever this creature and another creature attack different players". Each
    /// attacker attacks one thing (see [CR 508.1b]): the active player "announces which player,
    /// planeswalker, or battle each of the chosen creatures is attacking." A creature attacking a
    /// planeswalker or a battle attacks no player, as [CR 508.3a] has it: "'Whenever [a creature]
    /// attacks [a player, planeswalker, or battle], . . .' triggers if that creature is declared
    /// as an attacker attacking that player or permanent."
    ///
    /// Only the filter of [`crate::TriggerEvent::AttacksWithOther`], naming
    /// [`crate::Objects::This`], answers it, as the attackers are declared. The generic matcher
    /// answers false, and the card check refuses it elsewhere.
    ///
    /// [CR 508.1b]: https://yawgatog.com/resources/magic-rules/#R5081b
    /// [CR 508.3a]: https://yawgatog.com/resources/magic-rules/#R5083a
    AttackingAnotherPlayerThan(&'static crate::Objects),
    /// An attacking creature that no creature blocked, as ninjutsu's cost names it
    /// ([CR 509.1h]): "An attacking creature with one or more creatures declared as blockers
    /// for it becomes a blocked creature; one with no creatures declared as blockers for it
    /// becomes an unblocked creature." Nothing is unblocked before blockers are declared, so
    /// only the declare blockers, combat damage and end of combat steps have any.
    ///
    /// [CR 509.1h]: https://yawgatog.com/resources/magic-rules/#R5091h
    Unblocked,
    /// Entered the battlefield this turn and is still the same permanent.
    EnteredThisTurn,
    /// "Its controller has not controlled it continuously since the turn began"
    /// ([CR 302.6](https://yawgatog.com/resources/magic-rules/#R3026)): it entered this turn, or
    /// its control changed during it, also if it changed back. The object form of
    /// [`crate::Condition::CameUnderControlThisTurn`].
    CameUnderControlThisTurn,
    /// Entered the battlefield under your control this turn, whoever controls it now. Shaile.
    EnteredUnderYouThisTurn,
    /// Is a permanent you put a counter on this turn, also as it entered (see CR 122.6a), whoever
    /// controls it now and even if the counter is gone: "that you've put a counter on this turn".
    PutCounterOnThisTurn,
    /// [`Filter::PutCounterOnThisTurn`] of +1/+1 counters alone. Kid Loki.
    PutPlusOneCounterOnThisTurn,
    /// Is a card put into its graveyard this turn, from this zone or from anywhere.
    /// [Rules](event_docs#putintograveyardthisturn).
    PutIntoGraveyardThisTurn {
        from: Option<Zone>,
    },
    /// Is a card that was put into the graveyard it is in, from anywhere, in the combat phase in
    /// progress. It is false again once that phase ends. Storrev, Devkarin Lich.
    PutIntoGraveyardThisCombat,
    /// Is a card in a graveyard that you discarded this turn (cycling counts, CR 702.29a;
    /// madness not cast counts, CR 702.35c). Kept via `vellum_kernel`'s `Memo::DiscardedOn`.
    DiscardedByYouThisTurn,
    /// "You exiled with cards named [this name]" (Arcane Savant): a card in exile that you exiled
    /// before the game for a card of the name. [Rules](identity_docs#exiled-with-cards-named).
    ExiledWithCardsNamed(&'static str),
    /// Match this graveyard incarnation by its move this turn ([`GraveArrival`]).
    GraveArrival(GraveArrival),
    /// Is renowned ([CR 702.112b]): "Renowned is a designation that has no rules meaning other
    /// than to act as a marker that the renown ability and other spells and abilities can
    /// identify." Only a permanent can be, as Enshrouding Mist's "If it's renowned" and
    /// Consul's Lieutenant's "renowned" ask; a card in any other zone never passes.
    ///
    /// [CR 702.112b]: https://yawgatog.com/resources/magic-rules/#R702112b
    Renowned,
    /// Is suspected ([CR 701.60b]): "Suspected is a designation a permanent can have. Only
    /// permanents can have the suspected designation." "Whenever one or more suspected creatures you control attack" and "if
    /// the sacrificed creature was suspected" ask it; a card in any other zone never passes.
    ///
    /// [CR 701.60b]: https://yawgatog.com/resources/magic-rules/#R70160b
    Suspected,
    /// Has warp ([CR 702.185a]): a card with the keyword printed on its face, in any zone, and a
    /// card in its owner's hand to which a rule change gives it ([`crate::Governed::GrantWarp`]).
    /// Blade of the Swarm's "target exiled card with warp".
    ///
    /// [CR 702.185a]: https://yawgatog.com/resources/magic-rules/#R702185a
    HasWarp,
    /// Is a warped card in exile ([CR 702.185b]): "Some effects refer to “warped” cards in
    /// exile. A warped card in exile is one that was exiled by the delayed triggered ability
    /// created by a warp ability." It is one as long as the permission to cast it that the
    /// ability starts lasts ([`crate::PermitStatus::Warped`]), which is until it leaves exile.
    ///
    /// [CR 702.185b]: https://yawgatog.com/resources/magic-rules/#R702185b
    Warped,
    /// Is a foretold card in exile (see CR 702.143c), as long as the permission to cast it lasts
    /// ([`crate::PermitStatus::is_foretold`]): "each foretold card you own in exile".
    Foretold,
    /// Prints foretell (see CR 702.143a), in any zone: "target card with foretell", "spells that
    /// have foretell". A card that an effect gives foretell in a hand is not counted, since the
    /// effect itself asks which cards are "without foretell".
    HasForetell,
    /// Is a kicked spell ([CR 702.33d]): "If a spell's controller declares the intention to pay any
    /// of that spell's kicker costs, that spell has been “kicked.”" A permanent is no spell.
    ///
    /// [CR 702.33d]: https://yawgatog.com/resources/magic-rules/#R70233d
    WasKicked,
    /// Is a creature paired with no other by soulbond (see CR 702.95d), as soulbond's "another
    /// unpaired creature you control" says. A card in any other zone is never paired.
    Unpaired,
    /// Is the Ring-bearer of one of these players ([CR 701.54e]): "...“is your Ring-bearer”
    /// means “is on the battlefield under your control and has the Ring-bearer designation.”"
    /// The designation is the player's own, so a Ring-bearer another player took control of
    /// passes for nobody. The Ring's emblem and Frodo Baggins's "As long as Frodo Baggins is
    /// your Ring-bearer" ask it.
    ///
    /// [CR 701.54e]: https://yawgatog.com/resources/magic-rules/#R70154e
    RingBearer(&'static Players),
    /// Is a face-down permanent ([`crate::FaceIx::is_face_down`]) or a card exiled face down
    /// ([CR 406.3]): Ixidron's "face-down creatures" and Expose the Culprit's "target face-down
    /// creature"; `Filter::Not(&Filter::FaceDown)` is Whisperwood Elemental's "face-up" and
    /// Binding Negotiation's "face-up exiled card". A card in any other zone never passes. A rule
    /// change about spells reads it of the face the spell is cast with
    /// ([`crate::is_face_down_face`]): Goblin Maskmaker's "face-down spells you cast".
    ///
    /// [CR 406.3]: https://yawgatog.com/resources/magic-rules/#R4063
    FaceDown,
    /// Is a permanent that doesn't have a name, as a face-down one doesn't unless an effect gives
    /// it one ([CR 708.2a]): "a 2/2 face-down creature with no text, no name, no subtypes, and no
    /// mana cost". So is a permanent that is a copy of one. Pompous Gadabout's "creatures that
    /// don't have a name". A token has a name (see CR 111.4), and a card in any other zone never
    /// passes.
    ///
    /// [CR 708.2a]: https://yawgatog.com/resources/magic-rules/#R7082a
    Nameless,
    /// Is saddled ([CR 702.171b]): "Saddled is a designation that has no rules meaning other than
    /// to act as a marker that spells and abilities can identify." Only a permanent can be, until
    /// end of turn, as Caustic Bronco's "if this creature isn't saddled", Guardian Sunmare's
    /// "attacks while saddled" and District Mascot's ask; a card in any other zone never passes.
    ///
    /// [CR 702.171b]: https://yawgatog.com/resources/magic-rules/#R702171b
    Saddled,
    /// "Crewed by [this] this turn": a Vehicle for whose crew cost the ability's own source was
    /// tapped this turn ([CR 702.122b]): "A creature 'crews a Vehicle' when it's tapped to pay the
    /// cost to activate a Vehicle's crew ability." Whether the crew ability resolved doesn't matter.
    /// It is read only as the subject of a trigger, whose matcher passes the slot of the source plus
    /// one as X. Balthier and Fran.
    ///
    /// [CR 702.122b]: https://yawgatog.com/resources/magic-rules/#R702122b
    CrewedByThisThisTurn,
    /// "This creature and creatures banded with this creature": the ability's own source, and each
    /// attacker in its band now. [Rules](event_docs#bandedwiththis).
    BandedWithThis,
    /// "That crewed it this turn" or "that saddled it this turn".
    /// [Rules](event_docs#crewedorsaddledthisthisturn).
    CrewedOrSaddledThisThisTurn,
    /// [`Filter::CrewedOrSaddledThisThisTurn`] of a crew cost alone. Turtle Van.
    CrewedThisThisTurn,
    /// "Dealt damage by [this] this turn": a permanent to which the ability's own source dealt
    /// damage this turn, in combat or not. Read only by a "dies" trigger's subject and a replacement
    /// of dying ([`crate::Replacement::dies_to`]), which pass the slot of the source plus one as X.
    DealtDamageByThisThisTurn,
    /// "Dealt damage this turn by [a permanent]".
    /// [Rules](event_docs#dealtdamagebymatchingthisturn).
    DealtDamageByMatchingThisTurn(&'static Filter),
    /// "That blocked or was blocked by [a creature] this turn".
    /// [Rules](event_docs#blockedorblockedbymatchingthisturn).
    BlockedOrBlockedByMatchingThisTurn(&'static Filter),
    /// "That dealt combat damage to you this turn": a permanent that dealt combat damage this
    /// turn to the player this filter is read for (see CR 510.2). Damage to a planeswalker or
    /// battle is not dealt to the player. One that left and returned is a new object that has
    /// dealt none (see CR 400.7). Witch-king of Angmar.
    DealtCombatDamageToYouThisTurn,
    /// "That dealt damage to you this turn": as [`Filter::DealtCombatDamageToYouThisTurn`], but
    /// of any damage, in combat or not (see CR 120.2). Spear of Heliod.
    DealtDamageToYouThisTurn,
    /// A permanent controlled by a player who was dealt combat damage by at least `at_least`
    /// distinct creatures matching `sources` this turn (see CR 510.2). One that dealt it twice
    /// counts once. Each is read for its controller as it deals the damage. Admiral Beckett Brass.
    ControlledByDealtCombatDamageBy {
        sources: &'static Filter,
        at_least: u8,
    },
    /// A blocking creature. [Rules](event_docs#blocking).
    Blocking,
    /// A blocked creature ([CR 509.1h]): "A creature remains blocked even if all the creatures
    /// blocking it are removed from combat." An attacker that had a blocker declared for it
    /// stays blocked until it leaves combat or combat ends, as Smite's "target blocked
    /// creature" says. [`Filter::Unblocked`] is the attacker no blocker was declared for.
    ///
    /// [CR 509.1h]: https://yawgatog.com/resources/magic-rules/#R5091h
    Blocked,
    /// Has the value of this kind chosen for the object the filter is printed on.
    /// [Rules](identity_docs#chosen).
    Chosen(ChosenKind),
    /// One of these characteristics equals the chosen number.
    /// [Rules](identity_docs#chosennumberis).
    ChosenNumberIs(&'static [Stat]),
    /// A spell or ability on the stack that targets what `what` names. [Rules](event_docs#targets).
    Targets {
        what: &'static Recipients,
        only: bool,
    },
    /// A modified permanent ([CR 700.9]): "A permanent is modified if it has one or more counters
    /// on it (see rule 122), if it is equipped (see rule 301.5), or if it is enchanted by an Aura
    /// that is controlled by that permanent's controller (see rule 303.4)." Kodama of the West
    /// Tree. It is [`with_any_counter`], [`Filter::Equipped`] or `Filter::Enchanted { ours: true }`.
    /// A card in any other zone than the battlefield never passes.
    ///
    /// [CR 700.9]: https://yawgatog.com/resources/magic-rules/#R7009
    Modified,
    /// An equipped permanent: at least one Equipment is attached to it ([CR 301.5a]): "The creature
    /// an Equipment is attached to is called the “equipped creature.”" Armory Veteran's and
    /// Dwarfhold Champion's "as long as this creature is equipped". An Equipment counts as long as
    /// the layers leave it the subtype, so one that stops being an Equipment stops equipping.
    ///
    /// [CR 301.5a]: https://yawgatog.com/resources/magic-rules/#R3015a
    Equipped,
    /// [`Filter::Equipped`] by an Equipment that a filter accepts: "a creature you control with a
    /// legendary Equipment attached to it". At least one attached Equipment passes, whoever
    /// controls it ([CR 301.5d]): "An Equipment's controller is separate from the equipped
    /// creature's controller; the two need not be the same." The filter is read of the Equipment
    /// alone, so it names no object of a resolution. Kassandra, Eagle Bearer.
    ///
    /// [CR 301.5d]: https://yawgatog.com/resources/magic-rules/#R3015d
    EquippedWith(&'static Filter),
    /// A permanent enchanted by an Aura ([CR 303.4]); with `ours`, by an Aura its own
    /// controller controls, as "modified" asks. Without it, any Aura: "enchanted creature".
    /// "Enchanted by an Aura you control" is [`Filter::EnchantedByYou`].
    ///
    /// [CR 303.4]: https://yawgatog.com/resources/magic-rules/#R3034
    Enchanted {
        ours: bool,
    },
    /// A permanent enchanted by an Aura that the player who reads the filter controls: "creature
    /// that's enchanted by an Aura you control". It need not be that player's permanent ([CR
    /// 303.4e]): "An Aura's controller is separate from the enchanted object's controller or the
    /// enchanted player; the two need not be the same." [`Filter::Enchanted`] with `ours` asks for
    /// an Aura of the permanent's own controller instead. Eriette of the Charmed Apple.
    ///
    /// [CR 303.4e]: https://yawgatog.com/resources/magic-rules/#R3034e
    EnchantedByYou,
    /// Enchanted by an Aura other than this filter's source ([`Filter::reads_other_auras`]).
    EnchantedByAnother,
    /// A multicolored object ([CR 105.2b]): "A multicolored object is two or more of the five
    /// colors." Read of its colors as [`Filter::Colored`] is. Glass of the Guildpact's
    /// "Multicolored creatures you control", Guildpact Greenwalker and Maze Abomination.
    ///
    /// [CR 105.2b]: https://yawgatog.com/resources/magic-rules/#R1052b
    Multicolored,
    /// Shares at least one color with the spell the filter is part of, as conspire's "tap two
    /// untapped creatures you control that each share a color with it"
    /// ([CR 702.78a](https://yawgatog.com/resources/magic-rules/#R70278a)). A colorless spell
    /// shares a color with nothing. The caller passes the spell's colors as X
    /// ([`Filter::reads_this_colors`]). A search asks it of its ability's source, "a card that
    /// shares a color with this planeswalker" (Kasmina, Enigma Sage).
    SharesColorWithThis,
    /// Shares a creature type with the object the filter is printed on.
    /// [Rules](identity_docs#sharescreaturetypewiththis).
    SharesCreatureTypeWithThis,
    /// A card with a printed flashback ability ([CR 702.34a]): "Flashback appears on some
    /// instants and sorceries." It is read of the card as printed, so an exiled card needs no
    /// other quality, and a face-down card has none.
    ///
    /// [CR 702.34a]: https://yawgatog.com/resources/magic-rules/#R70234a
    HasFlashback,
    /// Has freerunning ([CR 702.173a]): "Freerunning is a static ability that functions on the
    /// stack." A card has it when the face that is up prints it, for a mana cost or an action, and
    /// a spell also while a rule change in force gives it one ([`crate::Governed::KeyedCost`]). A
    /// face-down object has none. Whether the cost is paid does not matter. Jacob Frye's "card with
    /// freerunning" and Brotherhood Headquarters' "a spell that has freerunning".
    ///
    /// [CR 702.173a]: https://yawgatog.com/resources/magic-rules/#R702173a
    HasFreerunning,
    /// Has disguise ([CR 702.168a]): "Disguise is a static ability that functions in any zone from
    /// which you could play the card it's on". It is read of the face that is up, so a
    /// face-down permanent passes for nobody, and a permanent that has lost all its abilities has
    /// none. Expose the Culprit's "face-up creatures you control with disguise".
    ///
    /// [CR 702.168a]: https://yawgatog.com/resources/magic-rules/#R702168a
    HasDisguise,
    /// Has a morph ability (see CR 702.37a, see CR 702.37b), read as
    /// [`Filter::HasDisguise`] is. Backslide, Dermoplasm, Master of the Veil, Weaver of Lies.
    HasMorph,
    /// "Has protection from anything": a permanent with protection from any quality, several
    /// counting once ([CR 702.16a]). Akroma, Vision of Ixidor.
    ///
    /// [CR 702.16a]: https://yawgatog.com/resources/magic-rules/#R70216a
    HasProtection,
    /// "Has a partner ability, partner with included" ([CR 702.124a]): "partner" or
    /// "partner with [name]", and no other variant. Akroma, Vision of Ixidor.
    ///
    /// [CR 702.124a]: https://yawgatog.com/resources/magic-rules/#R702124a
    HasPartner,
    /// Has disturb ([CR 702.146a]): "'Disturb [cost]' means 'You may cast this card transformed from
    /// your graveyard by paying [cost] rather than its mana cost.'" It is read as
    /// [`Filter::HasDisguise`] is. The back face doesn't have it, so a permanent that was cast for
    /// its disturb cost doesn't pass. Phantom Carriage's "card with flashback or disturb".
    ///
    /// [CR 702.146a]: https://yawgatog.com/resources/magic-rules/#R702146a
    HasDisturb,
    /// Has embalm ([CR 702.128a]): "Embalm is an activated ability that functions while the card
    /// with embalm is in a graveyard." It is read as [`Filter::HasDisturb`] is, with an embalm that
    /// an effect gives a card. Vizier of the Anointed's "card with eternalize or embalm".
    ///
    /// [CR 702.128a]: https://yawgatog.com/resources/magic-rules/#R702128a
    HasEmbalm,
    /// Has eternalize (see CR 702.129a), read as [`Filter::HasEmbalm`] is.
    HasEternalize,
    /// The card has a kicker ability, including multikicker (see CR 702.33c), paid or not: Murasa
    /// Sproutling's "card with a kicker ability". [`Filter::WasKicked`] asks if it was paid.
    HasKicker,
    /// Has unearth ([CR 702.84a]), as "If it has unearth" asks. It is read of the abilities the
    /// object has now: those of the face that is up which it has not lost, and those effects give
    /// it, a card in a graveyard included ([`crate::Modification::GrantToCards`]). A permanent that
    /// an unearth ability returned has unearth only if its text still says so.
    ///
    /// [CR 702.84a]: https://yawgatog.com/resources/magic-rules/#R70284a
    HasUnearth,
    /// Has level up ([`with_level_up`]).
    HasLevelUp,
    /// Has modular ([`with_modular`]).
    HasModular,
    /// Has fading ([`with_fading`]).
    HasFading,
    /// Has cumulative upkeep ([`with_cumulative_upkeep`]).
    HasCumulativeUpkeep,
    /// Has suspend (see CR 702.62a): the face that is up prints it, or an effect gave it. It says
    /// nothing of where the card is or what counters it has, which [`Filter::Suspended`] does:
    /// "each of those cards that has suspend". Ecstatic Beauty.
    HasSuspend,
    /// Has this exact partner ability ([`with_commander_keyword`]).
    CommanderKeyword(&'static CommanderKeyword),
    /// Has a cycling ability (see CR 702.29a), or typecycling, which is one (see CR 702.29f).
    /// It is read as [`Filter::HasUnearth`] is, with a cycling ability that an effect gives a card,
    /// in any zone: the ability exists where it can't be activated. Zenith Flare's "cards with a
    /// cycling ability in your graveyard".
    HasCycling,
    /// Has madness (see CR 702.35a): the face prints it, read as [`Filter::HasDisguise`] is, or a rule
    /// change gives it to the card ([`crate::Governed::GrantMadness`]), which no permanent has. "If
    /// it has madness" of a card discarded reads the card as it was in the hand. Anje Falkenrath.
    HasMadness,
    /// Has mutate (see CR 702.140a), read as [`Filter::HasDisguise`] is, and of a spell whether or
    /// not it was cast for its mutate cost, as Pollywog Symbiote asks.
    HasMutate,
    /// Has cascade (see CR 702.85a), printed or given: The First Doctor's "spell with cascade". A
    /// spell with several instances passes once (see CR 702.85c). Of a face alone, it asks what
    /// the face prints.
    HasCascade,
    /// Has awaken (see CR 702.113a), read as [`Filter::HasMutate`] is. Halimar Tidecaller.
    HasAwaken,
    /// "With toxic" ([CR 702.164a]): "Toxic is a static ability. It is written “toxic N,” where N
    /// is a number." It takes an object with a toxic ability of any N, its own or one an effect
    /// gave it, that it has not lost. A static ability may have it in an effect with no part in a
    /// layer before the sixth, such as one that gives a keyword or changes power and toughness.
    /// "Creature you control with toxic", as Slaughter Singer says.
    ///
    /// [CR 702.164a]: https://yawgatog.com/resources/magic-rules/#R702164a
    WithToxic,
    /// "Has an Adventure". [Rules](identity_docs#hasadventure).
    HasAdventure,
    /// An Aura whose enchant ability is "enchant creature": Tallowisp's search.
    EnchantsCreature,
    /// "Modal", of a spell: the spell ability of the face it was cast as has modes
    /// ([CR 700.2]): "A spell or ability is modal if it has two or more options in a bulleted
    /// list preceded by instructions for a player to choose a number of those options". Spree
    /// and tiered spells are modal. A permanent is no spell, so it is never modal.
    ///
    /// [CR 700.2]: https://yawgatog.com/resources/magic-rules/#R7002
    Modal,
    /// Has no abilities. [Rules](identity_docs#noabilities).
    NoAbilities,
    /// Has an activated ability, mana abilities among them.
    /// [Rules](identity_docs#hasactivatedability).
    HasActivatedAbility,
    /// Has an activated ability that isn't a mana ability: "creature cards with activated abilities
    /// that aren't mana abilities" ([CR 605.1a]). It is read as [`Filter::HasActivatedAbility`] is,
    /// but that neither an activated mana ability nor a basic land type's counts. An object with a
    /// mana ability and another activated ability has one. Tazri, Stalwart Survivor.
    ///
    /// [CR 605.1a]: https://yawgatog.com/resources/magic-rules/#R6051a
    HasNonManaActivatedAbility,
    /// Has an activated ability with {T} in its cost ([`has_tap_ability`]).
    HasTapAbility,
    /// Has rampage ([`has_rampage`]).
    HasRampage,
    /// Has a mana ability, activated or triggered. [Rules](identity_docs#hasmanaability).
    HasManaAbility,
    /// A permanent that could produce {C}: Break the Ice's "land that is snow or could produce
    /// {C}" and Obsidian Charmaw's "each land your opponents control that could produce {C}"
    /// (see [CR 106.7]). Its mana abilities' costs and its tapped state don't matter. A card
    /// off the battlefield never passes. The layers don't read it, so a static ability of a
    /// permanent can't have it.
    ///
    /// [CR 106.7]: https://yawgatog.com/resources/magic-rules/#R1067
    CouldProduceColorless,
    /// Is legendary, an artifact or a Saga. [Rules](identity_docs#historic).
    Historic,
    /// Is on this side of a block with one of these objects. [Rules](event_docs#incombatwith).
    InCombatWith(CombatSide, &'static crate::Objects),
    /// "Attacking the same player, planeswalker or battle as that object".
    /// [Rules](event_docs#attackingsameas).
    AttackingSameAs(&'static crate::Objects),
    /// Has this exact number of colors ([CR 105.2a], [CR 105.2b]): Niv-Mizzet, Supreme's "that's
    /// exactly two colors" (`ColorCount(2)`). Read as [`Filter::Multicolored`] is.
    ///
    /// [CR 105.2a]: https://yawgatog.com/resources/magic-rules/#R1052a
    /// [CR 105.2b]: https://yawgatog.com/resources/magic-rules/#R1052b
    ColorCount(u8),
    /// Is a permanent whose protector is one of these players. [Rules](event_docs#protectedby).
    ProtectedBy(&'static Players),
    /// Is a double-faced card or a permanent or spell represented by one ([CR 712.1]): "A
    /// double-faced card has a Magic card face on one side and a full Magic card face on the
    /// other." A modal double-faced card is one, whichever face is up, and so is a token made with
    /// two faces. A meld card is not (see CR 713.1), nor is a split card, an adventurer card or
    /// any other card with two sets of characteristics on one side. Overgrown Pest.
    ///
    /// [CR 712.1]: https://yawgatog.com/resources/magic-rules/#R7121
    DoubleFaced,
    /// Is a transformed permanent ([CR 701.27h]): "This phrase refers to a double-faced permanent
    /// on the battlefield with its back face up." A modal double-faced permanent, a melded one and
    /// a merged one are never transformed, nor is a card in another zone. Mutagen Connoisseur.
    ///
    /// [CR 701.27h]: https://yawgatog.com/resources/magic-rules/#R70127h
    Transformed,
    /// "That was activated this turn". [Rules](event_docs#activatedthisturn).
    ActivatedThisTurn,
    /// Has a card type in common with one of these objects.
    /// [Rules](identity_docs#sharescardtypewith).
    SharesCardTypeWith(&'static crate::Objects),
    /// Has a creature type in common with one of these (CR 205.3m), or with each that a cost took
    /// ([`crate::Objects::Paid`]), named by a resolution (as last known once gone, CR 608.2h), a
    /// static ability or a graveyard cast trigger ([`Filter::shares_type_with_graveyard`]).
    SharesCreatureTypeWithObjects(&'static crate::Objects),
    /// Has a color in common with one of these objects (CR 105.2), named by a resolution or static.
    SharesColorWithObjects(&'static crate::Objects),
    /// Has one of these qualities in common with one of these objects ([`SharedQuality`]).
    SharesOneOf(&'static &'static [SharedQuality], &'static crate::Objects),
    /// Is the target of an ability on the stack whose source this filter accepts, as the source is now
    /// or last was: "that isn't the target of an ability from another creature named Goblin Artisans".
    /// [Rules](identity_docs#targetedbyabilityof).
    TargetedByAbilityOf(&'static Filter),
    /// "The last card you drew this turn", while it has stayed in its owner's hand.
    /// [Rules](identity_docs#lastcarddrawnthisturn).
    LastCardDrawnThisTurn,
    /// "With a name originally printed in the Homelands expansion" ([`crate::SetCode`], CR 201.2).
    NameFirstPrintedIn(&'static crate::SetCode),
    /// Could be every target of this spell or ability: "that spell could target" (see CR 707.10c).
    CouldBeTargetedBy(&'static crate::Objects),
    /// Is an Aura that could enchant one of these: "that could enchant it" ([`could_enchant`]).
    CouldEnchant(&'static crate::Objects),
    /// Could be enchanted by every one of these Auras ([`enchantable_by_all`]).
    EnchantableByAll(&'static crate::Objects),
    /// "Mana from [a permanent of one of these card types] was spent to cast it", of a spell on the
    /// stack ([CR 106.3]): "If mana is produced by an ability, the source of that mana is the source
    /// of that ability". The source is judged as it makes the mana. A copy was not cast (see
    /// CR 707.10), so it never passes. Shadow the Hedgehog.
    ///
    /// [CR 106.3]: https://yawgatog.com/resources/magic-rules/#R1063
    PaidWithManaFrom(crate::Types),
    /// Is the nth spell cast this turn, by all or by its caster, on the stack ([`nth_cast_this_turn`]).
    SpellCastOrdinalThisTurn(crate::CastNumber),
    /// [`Filter::GreatestOfController`] among the permanents of these types that anyone controls:
    /// "each creature with the greatest mana value". A static ability may ask for a mana value.
    Greatest(Stat, crate::Types),
    /// Has the same name as a spell that anyone cast this turn (see CR 201.2a).
    SameNameAsSpellCastThisTurn,
    /// Entered the battlefield since your last turn ended, or this game if none of yours has.
    EnteredSinceYourLastTurnEnded,
    /// Is suspended: a card in exile that has suspend and a time counter on it (see CR 702.62b).
    Suspended,
    /// Is a prepared permanent, or a prepare spell on the stack ([`prepared`]).
    Prepared,
    Goaded, // By anyone (see CR 701.15b).
    /// Attacks while no other creature does ([`crate::Condition::AttackingAlone`], see CR 506.5).
    AttackingAlone,
    /// What it did, or what happened to it, that the game keeps for a card that asks ([`PastFact`]).
    Past(PastFact),
    /// Is stickered, with any sticker or with one of this kind ([CR 123.4]): "An object is
    /// “stickered” if it currently has any kind of sticker on it." It is asked of an object in any
    /// public zone, whoever controls it.
    ///
    /// [CR 123.4]: https://yawgatog.com/resources/magic-rules/#R1234
    Stickered(Option<crate::StickerKind>),
}

mod builders;
mod carried;
mod cast;
mod chosen;
mod colors;
mod combat_side;
mod crewed;
mod damaged;
pub mod event_docs;
mod grave_arrival;
pub mod identity_docs;
mod last_known;
mod other_auras;
mod party;
mod past;
mod printed;
mod queries;
mod shared_quality;
mod source_name;
mod source_quality;
pub mod stat;
mod stat_reads;
mod triggering_power;

pub use builders::*;
pub use combat_side::CombatSide;
pub use grave_arrival::GraveArrival;
pub use past::PastFact;
pub use shared_quality::SharedQuality;
pub use stat::{Stat, StatValue};
