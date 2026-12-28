//! `Filter`: the predicates targets and affected sets are written in.

use crate::ChosenKind;
use crate::characteristics::{Keywords, Supertypes, Types};
use crate::counter::CounterKind;
use crate::effect::{Players, Recipients};
use crate::ids::Zone;
use crate::words::{ColorWords, SubtypeWord};

impl Filter {
    /// "Your commander" designates a card you own, regardless of its zone or controller.
    pub const YOUR_COMMANDER_CARD: Self = Self::All(&[Self::Commander, Self::Owned(&Players::You)]);

    /// "Target opponent whose turn it is", for a player target. The condition is read
    /// from the perspective of each candidate opponent.
    pub const ACTIVE_OPPONENT: Self = Self::Whose(&Players::Who(
        &Players::EachOpponent,
        &crate::Condition::TurnOf(Players::You),
    ));
}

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
    /// Is at least one of these colors: "a blue card". The words are read as
    /// [`Filter::SubtypeWord`]'s is; [`Filter::Colors`] builds it.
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
    /// Controlled by (on the battlefield or stack) or owned by (elsewhere) one of these players,
    /// read for the controller of the spell or ability the filter is part of: "you control", "an
    /// opponent controls", "your graveyard" ([CR
    /// 109.4](https://yawgatog.com/resources/magic-rules/#R1094)): "Only objects on the stack or on
    /// the battlefield have a controller." Held by reference, as a [`Players`] names objects and so
    /// filters.
    ///
    /// The players are the card's words, not what they come to in a two-player game. "You don't
    /// control" is `Filter::Not(&Filter::Whose(&Players::You))`, which a teammate's object passes
    /// and [`Players::EachOpponent`] does not ([CR
    /// 102.3](https://yawgatog.com/resources/magic-rules/#R1023)): "a player's teammates are the
    /// other players on their team, and the player's opponents are all players not on their team."
    Whose(&'static Players),
    /// Owned by one of these players, wherever it is, read as [`Filter::Whose`] is: "creature you
    /// own" ([CR 108.3]): "The owner of a card in the game is the player who started the game with
    /// it in their deck."
    ///
    /// [CR 108.3]: https://yawgatog.com/resources/magic-rules/#R1083
    Owned(&'static Players),
    /// Owned by the player who controls it: "a spell they don't own" is
    /// `Filter::Not(&Filter::OwnedByController)` of a spell a player casts, whoever controls the
    /// ability that asks. The two differ as [CR 108.3] says: "The owner of a card in the game is
    /// the player who started the game with it in their deck." A copy of a spell is owned by
    /// "the player under whose control it was put on the stack" ([CR 112.2]). An object with no
    /// owner, as in a zone players share, counts as owned, and so does a card in a zone where
    /// it has no controller. Gonti, Night Minister.
    ///
    /// [CR 108.3]: https://yawgatog.com/resources/magic-rules/#R1083
    /// [CR 112.2]: https://yawgatog.com/resources/magic-rules/#R1122
    OwnedByController,
    Tapped,
    /// Was declared as an attacker this turn (see CR 508.4).
    AttackedThisTurn,
    /// Was declared as a blocker this turn, even if it has left combat since (see CR 509.1g).
    BlockedThisTurn,
    /// Was declared as an attacker or blocker since your last upkeep ended (see CR 508.4, 509.1g).
    AttackedOrBlockedSinceYourLastUpkeep,
    /// Was declared as an attacker in the combat phase in progress, and is the same object still
    /// (see CR 508.4). A creature put onto the battlefield attacking never attacked. It stays true
    /// of one removed from combat, and is false again once the combat phase ends. Tolsimir,
    /// Midnight's Light's "if Tolsimir attacked this combat".
    AttackedThisCombat,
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
    /// Is a token ([CR 111.1](https://yawgatog.com/resources/magic-rules/#R1111)): "Some
    /// effects put tokens onto the battlefield." Not a token is "nontoken".
    Token,
    /// Is a commander ([CR 903.3]): "This designation is not a characteristic of the object
    /// represented by the card; rather, it is an attribute of the card itself." A copy of a
    /// commander is not one. Not a commander is "noncommander".
    ///
    /// What it names depends on the zone it is read in ([CR 903.3d]): "If an effect refers to
    /// controlling a commander, it refers to a permanent on the battlefield that is a commander. If
    /// an effect refers to casting a commander, it refers to a spell that is a commander. If an
    /// effect refers to a commander in a specific zone, it refers to a card in that zone that is a
    /// commander." So Bastion Protector's "commander creatures you control" is this with
    /// [`Filter::Whose`] over the battlefield, and Command Beacon's "your commander ... from the
    /// command zone" is this with [`Filter::Owned`] over that zone
    /// ([`crate::your_commander_in_command_zone`]). In a game without commanders it passes nothing.
    ///
    /// [CR 903.3]: https://yawgatog.com/resources/magic-rules/#R9033
    /// [CR 903.3d]: https://yawgatog.com/resources/magic-rules/#R9033d
    Commander,
    /// Has this name: "creatures named Wolves of the Hunt"
    /// ([CR 201.2a](https://yawgatog.com/resources/magic-rules/#R2012a)): "Two or more objects
    /// have the same name if they have at least one name in common". A name is a copiable
    /// value ([CR 707.2](https://yawgatog.com/resources/magic-rules/#R7072)), so a copy of a
    /// permanent with the name has it too. A face-down permanent has no name and never passes.
    Named(&'static str),
    /// Has a name in common with one of these objects, as Surgical Extraction's "cards with the
    /// same name as that card" and Maelstrom Pulse's "all other permanents with the same name
    /// as that permanent" ([CR 201.2a]): "Two or more objects have the same name if they have
    /// at least one name in common". Names are copiable values, which no text-changing effect
    /// touches, and a split card off the stack has both. An object with no name shares none. Only a resolution reads it ([`Filter::compares_names`]), or the matcher of a
    /// cast ([`Filter::compares_with_cards`]) or an entry ([`Filter::is_named_as_exiled`]).
    ///
    /// [CR 201.2a]: https://yawgatog.com/resources/magic-rules/#R2012a
    SameNameAs(&'static crate::Objects),
    /// [`Filter::SameNameAs`] of the cards spliced onto these spells, even once countered.
    SameNameAsSplicedOnto(&'static crate::Objects),
    /// Some other permanent that the inner filter accepts has a name in common with it. Under
    /// [`Filter::Not`] it is Yenna, Redtooth Regent's "that doesn't have the same name as another
    /// permanent you control" and The Apprentice's Folly's "that doesn't have the same name as a
    /// token you control". Unlike [`Filter::SameNameAs`] it names no object of a resolution, so a
    /// target's filter may ask it, as the target is chosen and again as the spell or ability
    /// resolves ([CR 608.2b]). "Two or more objects have the same name if they have at least one
    /// name in common" ([CR 201.2a]), so either name of a Room with both doors unlocked counts, and
    /// "an object with no name doesn't have the same name as any other object", so a face-down
    /// permanent never passes. The layers read no names, so a static ability can't have it.
    ///
    /// [CR 201.2a]: https://yawgatog.com/resources/magic-rules/#R2012a
    /// [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b
    SharesNameWithAnother(&'static Filter),
    /// Is one of these objects, which the resolution names. Under [`Filter::Not`] it is Saw's
    /// "a permanent other than that creature or this Equipment". An object that has left is a
    /// new object ([CR 400.7]), so it is none of them. Only the instructions of a resolving
    /// spell or ability read it ([`Filter::compares_names`]), and a target reads "other" of
    /// [`crate::Objects::This`] in one alternative: "creatures and/or other planeswalkers".
    ///
    /// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
    OneOf(&'static crate::Objects),
    /// Is attached to one of these objects ([CR 701.3a]): "To attach an Aura, Equipment, or
    /// Fortification to an object or player means to take it from where it currently is and put
    /// it onto that object or player." With [`crate::Objects::AttachedTo`], With Great Power's
    /// "each Aura and Equipment attached to it" counts what is attached to the enchanted
    /// creature, itself among them. A static ability's amount reads it as its layer applies,
    /// and the instructions of a resolving spell or ability as they read [`Filter::OneOf`]
    /// ([`Filter::compares_names`]). [`crate::Objects::All`] is any one host: "to a creature".
    /// A target reads only every permanent: Aura Graft's "Aura that's attached to a permanent".
    ///
    /// [CR 701.3a]: https://yawgatog.com/resources/magic-rules/#R7013a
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
    /// [`Filter::GreatestOfController`] with the least value instead of the greatest: Witch-king,
    /// Bringer of Ruin's "a creature with the least power among creatures they control". Tied
    /// permanents all pass, so a sacrifice lets their controller choose among them.
    LeastOfController(Stat, crate::Types),
    /// Of the permanents with one of the first types and none of the second ([`with_least`]).
    Least(Stat, crate::Types, crate::Types),
    /// Shares a creature type with some permanent the inner filter accepts, read for the same
    /// "you": Radagast the Brown's "a creature card that doesn't share a creature type with a
    /// creature you control", under [`Filter::Not`]. Creatures and kindreds share their creature
    /// types (see CR 205.3m): one is enough, and a changeling has all. The layers don't read it.
    /// With [`Filter::YOUR_COMMANDER_CARD`], compare with each commander in any zone.
    SharesCreatureTypeWith(&'static Filter),
    /// Shares at least one color with some permanent the inner filter accepts, read for the same
    /// "you": Ringsight's "a card that shares a color with a legendary creature you control". A
    /// colorless object shares none (see CR 105.1). The layers don't read it.
    SharesColorWith(&'static Filter),
    /// Shares a color with the top card of "your" library ([`shares_color_with_library_top`]).
    SharesColorWithLibraryTop,
    /// Shares a land type with some permanent the inner filter accepts, read for the same "you":
    /// Hiveheart Shaman's "a basic land card that doesn't share a land type with a land you
    /// control", under [`Filter::Not`]. Every subtype correlated with lands counts, not the basic
    /// ones alone ([CR 205.3i]): "Lands have their own unique set of subtypes; these subtypes are
    /// called land types." A land with none, such as Wastes, shares one with nothing. The layers
    /// don't read it, so a static ability can't have it.
    ///
    /// [CR 205.3i]: https://yawgatog.com/resources/magic-rules/#R2053i
    SharesLandTypeWith(&'static Filter),
    /// A spell on the stack that was cast from its owner's hand: Wash Away's "target spell that
    /// wasn't cast from its owner's hand", under [`Filter::Not`]. A hand holds only its owner's
    /// cards (see CR 400.3), so this asks whether it was cast from a hand at all. A copy of a
    /// spell wasn't cast (see CR 707.10), and nothing off the stack passes.
    CastFromOwnersHand,
    /// Has a mana value, power or toughness that compares with a number as `cmp` says:
    /// Disdainful Stroke's "spell with mana value 4 or greater", Repeal's "nonland permanent
    /// with mana value X", casualty's "a creature with power N or greater" ([`Stat`],
    /// [`StatValue`]). The snake-case constructors in [`stat`] build the common ones.
    Stat {
        stat: Stat,
        cmp: crate::effect::Comparison,
        value: StatValue,
    },
    /// Its printed mana cost is exactly one of these, as Urza's Saga's "artifact card with
    /// mana cost {0} or {1}" says ([CR 202.1a]): "The mana cost of an object represents what
    /// a player must spend from their mana pool to cast that card." This is no test of mana
    /// value: a card whose cost is {U} or {X} is not one of {0} and {1}, and a card with no
    /// mana cost has none to compare ([CR 202.1b]): "Some objects have no mana cost." The
    /// cost is the object's copiable one, so a copy has the cost of what it copies.
    ///
    /// [CR 202.1a]: https://yawgatog.com/resources/magic-rules/#R2021a
    /// [CR 202.1b]: https://yawgatog.com/resources/magic-rules/#R2021b
    ManaCostIs(&'static [crate::mana::ManaCost]),
    /// "With {X} in its mana cost" (see CR 107.3): read of the printed cost, whatever X was.
    ManaCostHasX,
    /// "With {H} in its mana cost": a Phyrexian mana symbol (see CR 107.4f), however it was paid.
    HasPhyrexianMana,
    Not(&'static Filter),
    All(&'static [Filter]),
    AnyOf(&'static [Filter]),
    /// Is in this zone: "in your graveyard", with [`Filter::Whose`] for whose. A filter that
    /// only names objects in a zone needs none, so only an effect that reaches every zone
    /// ([`crate::Objects::Everywhere`]) says one.
    InZone(Zone),
    /// Is currently attacking. This includes creatures that entered the battlefield
    /// attacking and ends when the creature leaves combat.
    Attacking,
    /// Is attacking "you" or a planeswalker "you" control, never a battle you protect (see [CR
    /// 508.1b]): the active player "announces which player, planeswalker, or battle each of the
    /// chosen creatures is attacking." Tomik, Wielder of Law's "if two or more of those creatures
    /// are attacking you and/or planeswalkers you control" counts them. No static ability of a
    /// permanent may ask it, because the layers don't watch who controls the planeswalker.
    ///
    /// [CR 508.1b]: https://yawgatog.com/resources/magic-rules/#R5081b
    AttackingYouOrYourPlaneswalkers,
    /// Is attacking one of these players, never a planeswalker or a battle (see [CR 508.1b]):
    /// Oviya, Automech Artisan's "creature that's attacking one of your opponents", with
    /// [`crate::Players::EachOpponent`]. A creature whose planeswalker or battle left combat
    /// attacks no player ([CR 506.4c]): "It continues to be an attacking creature, although it is
    /// not attacking any player, planeswalker, or battle." The players are "you", "an opponent",
    /// any player, or, of the permanents a static ability of an Aura affects,
    /// [`crate::Players::Enchanted`]: Curse of Hospitality's "creatures attacking enchanted
    /// player".
    ///
    /// [CR 506.4c]: https://yawgatog.com/resources/magic-rules/#R5064c
    /// [CR 508.1b]: https://yawgatog.com/resources/magic-rules/#R5081b
    AttackingPlayer(&'static crate::Players),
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
    /// Entered the battlefield under your control this turn, whoever controls it now. Shaile.
    EnteredUnderYouThisTurn,
    /// Is a permanent you put a counter on this turn, also as it entered (see CR 122.6a), whoever
    /// controls it now and even if the counter is gone: "that you've put a counter on this turn".
    PutCounterOnThisTurn,
    /// Is a card that was put into the graveyard it is in this turn, from the zone `from` or from
    /// anywhere: Faith's Reward's "permanent cards in your graveyard that were put there from the
    /// battlefield this turn" and Garna, the Bloodflame's "that were put there from anywhere this
    /// turn". What the card was in the zone it left does not matter, so a land that an effect made
    /// a creature is no creature card. It is judged by its latest arrival ([CR 400.7]): "An object
    /// that moves from one zone to another becomes a new object with no memory of, or relation to,
    /// its previous existence." An object anywhere else never passes.
    ///
    /// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
    PutIntoGraveyardThisTurn {
        from: Option<Zone>,
    },
    /// Is a card that was put into the graveyard it is in, from anywhere, in the combat phase in
    /// progress. It is false again once that phase ends. Storrev, Devkarin Lich.
    PutIntoGraveyardThisCombat,
    /// Is a card in a graveyard that you discarded this turn, for any reason, and that has stayed
    /// there since: "all cards in your graveyard that you cycled or discarded this turn". To cycle a
    /// card is to discard it for a cost ([CR 702.29a]): "“Cycling [cost]” means “[Cost], Discard
    /// this card: Draw a card.”" A card with madness that was exiled and then not cast counts too
    /// ([CR 702.35c]): "effects referencing the discarded card can find that card." Kept only in a
    /// game with a card that asks (`vellum_kernel`'s `Memo::DiscardedOn`).
    ///
    /// [CR 702.29a]: https://yawgatog.com/resources/magic-rules/#R70229a
    /// [CR 702.35c]: https://yawgatog.com/resources/magic-rules/#R70235c
    DiscardedByYouThisTurn,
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
    /// cost to activate a Vehicle's crew ability." Whether the crew ability resolved, or something
    /// else made the Vehicle a creature, doesn't matter. It is read only as the subject of a
    /// trigger, whose matcher passes the slot of the source plus one as X. Balthier and Fran.
    ///
    /// [CR 702.122b]: https://yawgatog.com/resources/magic-rules/#R702122b
    CrewedByThisThisTurn,
    /// "That crewed it this turn" or "that saddled it this turn": a creature tapped this turn to
    /// pay the crew or saddle cost of the ability's own source ([CR 702.122b], [CR 702.171c]): "A
    /// creature “saddles” a permanent as it's tapped to pay the cost to activate a permanent's
    /// saddle ability." Whether the ability resolved doesn't matter, nor who controls the
    /// creature now, but one that left the battlefield and returned is a new object and doesn't
    /// pass. The source may have left. Only a target and the objects a resolving ability names
    /// may ask it: their readers pass the source ([`Filter::reads_mounted_by`]). Giant Beaver,
    /// Rambling Possum, The Gitrog, Ravenous Ride and Fortune, Loyal Steed.
    ///
    /// [CR 702.122b]: https://yawgatog.com/resources/magic-rules/#R702122b
    /// [CR 702.171c]: https://yawgatog.com/resources/magic-rules/#R702171c
    CrewedOrSaddledThisThisTurn,
    /// "Dealt damage by [this] this turn": a permanent to which the ability's own source dealt
    /// damage this turn, in combat or not. Read only by a "dies" trigger's subject and a replacement
    /// of dying ([`crate::Replacement::dies_to`]), which pass the slot of the source plus one as X.
    DealtDamageByThisThisTurn,
    /// "Dealt damage this turn by [a permanent]": a permanent to which a source the filter
    /// accepts dealt damage this turn, combat damage or any other ([CR 120.1]): "An object that
    /// deals damage is the source of that damage." The source is read as it deals the damage, and
    /// "you" in its filter is the player this filter is read for, so "a Spider you controlled"
    /// is a Spider that player controlled then, even if it has left since. The source is a
    /// permanent, or a spell where the filter names spells ([`Filter::names_spells`]). Damage that
    /// was prevented was not dealt (see CR 615.6). Shelob, Child of Ungoliant. Of the one object a
    /// delayed ability carries it is [`Filter::DEALT_DAMAGE_BY_CARRIED`].
    ///
    /// [CR 120.1]: https://yawgatog.com/resources/magic-rules/#R1201
    DealtDamageByMatchingThisTurn(&'static Filter),
    /// "That blocked or was blocked by [a creature] this turn": a creature declared as a blocker
    /// this turn for one the filter accepts, or an attacker for which such a creature was
    /// declared ([CR 509.1h]): "An attacking creature with one or more creatures declared as
    /// blockers for it becomes a blocked creature". The other creature is read as the blocks are
    /// declared, and may have left or changed since. It stays true after combat until the turn
    /// ends, as long as the creature is the same object. You Cannot Pass!
    ///
    /// [CR 509.1h]: https://yawgatog.com/resources/magic-rules/#R5091h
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
    /// A blocking creature ([CR 509.1g]): "Each chosen creature still controlled by the
    /// defending player becomes a blocking creature. ... It remains a blocking creature until
    /// it's removed from combat or the combat phase ends, whichever comes first."
    /// Righteousness's "target blocking creature" and Eiganjo, Seat of the Empire's "attacking or
    /// blocking creature" (with [`Filter::Attacking`] in an [`Filter::AnyOf`]). A creature
    /// blocking one creature in particular is [`Filter::InCombatWith`].
    ///
    /// [CR 509.1g]: https://yawgatog.com/resources/magic-rules/#R5091g
    Blocking,
    /// A blocked creature ([CR 509.1h]): "A creature remains blocked even if all the creatures
    /// blocking it are removed from combat." An attacker that had a blocker declared for it
    /// stays blocked until it leaves combat or combat ends, as Smite's "target blocked
    /// creature" says. [`Filter::Unblocked`] is the attacker no blocker was declared for.
    ///
    /// [CR 509.1h]: https://yawgatog.com/resources/magic-rules/#R5091h
    Blocked,
    /// Has the value of `kind` chosen as the permanent the filter is printed on entered
    /// ([`crate::Replacement::choose_as_enters`]), or chosen earlier in the same resolution
    /// ([`crate::Effect::ChooseValue`]) ([CR 607.2d]): "If an object has an ability printed on
    /// it that causes a player to 'choose a [value]' and an ability printed on it that refers to
    /// 'the chosen [value],' ... those abilities are linked." With no value chosen, nothing
    /// passes. By kind:
    ///
    /// - [`ChosenKind::Color`]: its colors include the chosen color, as Heraldic Banner's
    ///   "Creatures you control of the chosen color".
    /// - [`ChosenKind::CreatureType`]: it has the chosen creature type, as Metallic Mimic's
    ///   "creature you control of the chosen type" and Cavern of Souls' "creature spell of the
    ///   chosen type"; a changeling has every one.
    /// - [`ChosenKind::PlaneswalkerType`]: it has the chosen planeswalker type.
    /// - [`ChosenKind::BasicLandType`]: it has the chosen basic land type.
    /// - [`ChosenKind::CardType`]: it has the chosen card type, as Fertile Imagination's "each
    ///   card of the chosen type".
    /// - [`ChosenKind::CardName`]: it has the chosen name, as Cabal Therapy's "discards all
    ///   cards with that name" and Disruptor Flute's "Spells with the chosen name" ([CR 201.2a]):
    ///   "Two or more objects have the same name if they have at least one name in common". A
    ///   name is a copiable value, so a split card has both of its halves' names, and "another
    ///   card" is no card's name. A resolution, a spell's cost ([`Filter::compares_names`]) and a
    ///   static ability of the permanent that chose it read it.
    ///
    /// A chosen player is no characteristic: "the chosen player's" is
    /// `Filter::Whose(&Players::Chosen)`, and `check` refuses this of a player or a word. A source
    /// remembers one chosen value, so a filter reads at most one ([`Filter::reads_chosen`]).
    ///
    /// [CR 201.2a]: https://yawgatog.com/resources/magic-rules/#R2012a
    /// [CR 607.2d]: https://yawgatog.com/resources/magic-rules/#R6072d
    Chosen(ChosenKind),
    /// An object with any of the listed characteristics (mana value, power, or toughness) equal
    /// to the chosen number ([CR 607.2d], [CR 202.3e], [CR 208.3]). A creature, or a noncreature
    /// object off the battlefield with printed power and toughness (such as a Vehicle spell), has
    /// power and toughness; other objects have only mana value.
    ///
    /// [CR 607.2d]: https://yawgatog.com/resources/magic-rules/#R6072d
    /// [CR 202.3e]: https://yawgatog.com/resources/magic-rules/#R2023e
    /// [CR 208.3]: https://yawgatog.com/resources/magic-rules/#R2083
    ChosenNumberIs(&'static [Stat]),
    /// A spell or ability on the stack that targets what `what` names ([CR 115.9b]): Akroan
    /// Skyguard's and Gnarlback Rhino's "a spell that targets this creature", Leyline of
    /// Resonance's "targets only a single creature you control" (`only`, [CR 115.9c]), Icefall
    /// Regent's "Spells your opponents cast that target this creature". Read only by the
    /// subject of a trigger on casting a spell or activating an ability, by a target spec's
    /// filter for a spell and by a rule that changes what spells cost, where the caller passes the source's slot as X
    /// ([`Filter::reads_spell_targets`]).
    ///
    /// A spell with several targets, one of them what `what` names, passes. It is one spell,
    /// so it passes once however many of its targets that is.
    ///
    /// `what` is [`crate::Objects::This`] or [`crate::Objects::All`] on the battlefield, the stack
    /// or a graveyard among [`Recipients::Permanents`], or [`crate::Players::You`],
    /// [`crate::Players::EachOpponent`], [`crate::Players::EachPlayer`] for "a player" or the
    /// player the source enchants, [`crate::Players::Enchanted`], among [`Recipients::Players`], or
    /// [`Recipients::Both`] of permanents and players, with [`crate::Players::EachPlayer`] for "a
    /// creature or player" and never the enchanted player.
    ///
    /// [CR 115.9b]: https://yawgatog.com/resources/magic-rules/#R1159b
    /// [CR 115.9c]: https://yawgatog.com/resources/magic-rules/#R1159c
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
    /// controller controls, as "modified" asks and Killian, Decisive Mentor's "enchanted by an
    /// Aura you control" says. Without it, any Aura: "enchanted creature".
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
    /// Shares a creature type with the object the filter is printed on ([CR 702.38a]): amplify's
    /// "cards from your hand that share a creature type with it", Aven Warhawk's and Kilnmouth
    /// Dragon's, and the same test Coat of Arms and Kindred Discovery make. A changeling is
    /// every creature type (see CR 702.73a), so it shares one with any object that has one. The
    /// reader passes the slot of the filter's source plus one as X, as [`Filter::Targets`]'s
    /// does; with X 0 there is no source and nothing passes.
    ///
    /// [CR 702.38a]: https://yawgatog.com/resources/magic-rules/#R70238a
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
    /// Has a cycling ability (see CR 702.29a), or typecycling, which is one (see CR 702.29f).
    /// It is read as [`Filter::HasUnearth`] is, with a cycling ability that an effect gives a card,
    /// in any zone: the ability exists where it can't be activated. Zenith Flare's "cards with a
    /// cycling ability in your graveyard".
    HasCycling,
    /// Has mutate (see CR 702.140a), read as [`Filter::HasDisguise`] is, and of a spell whether or
    /// not it was cast for its mutate cost, as Pollywog Symbiote asks.
    HasMutate,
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
    /// "Has an Adventure" ([CR 716.2a]): "If an effect refers to a card, spell, or permanent that
    /// “has an Adventure,” it refers to an object that has the alternative characteristics of an
    /// Adventure spell, even if the object currently doesn’t use them." A copy and a token that is a
    /// copy of one pass. A spell cast as an Adventure does not, since it "has only its alternative
    /// characteristics" ([CR 716.3b]), and the cards' rulings say so of it. Nor does a face-down
    /// object, a split card or an omen card. Edgewall Inn's "target card that has an Adventure
    /// from your graveyard".
    ///
    /// [CR 716.2a]: https://yawgatog.com/resources/magic-rules/#R7162a
    /// [CR 716.3b]: https://yawgatog.com/resources/magic-rules/#R7163b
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
    /// Has no abilities: "a creature card with no abilities". A permanent is read after the
    /// layers, so one that lost its abilities has none and one that was given flying has one. A
    /// quality an effect states is no ability ([CR 113.12]): "A Runeclaw Bear enchanted by an
    /// Aura that says “Enchanted creature is red” or “Enchanted creature can’t be blocked” would
    /// get +2/+2." A card elsewhere also has the ways its text gives to cast it, such as kicker,
    /// and what an effect gives it there. Fang-Druid Summoner and Rise from the Wreck.
    ///
    /// [CR 113.12]: https://yawgatog.com/resources/magic-rules/#R11312
    NoAbilities,
    /// Has an activated ability, mana abilities among them: The Enigma Jewel's "nonlands with
    /// activated abilities" ([CR 602.1]): "Activated abilities have a cost and an effect. They
    /// are written as “[Cost]: [Effect.] [Activation instructions (if any).]”" Keywords that are
    /// activated abilities, such as equip, cycling and crew, count, and so does a basic land
    /// type's mana ability. Suspend, plot and foretell are special actions and don't count. A
    /// permanent is read with what effects gave it and took from it. The layers don't read it,
    /// so a static ability can't have it.
    ///
    /// [CR 602.1]: https://yawgatog.com/resources/magic-rules/#R6021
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
    /// Has a mana ability: "an artifact card with a mana ability". An activated mana ability counts
    /// ([CR 605.1a]), a basic land type's among them, and so does a triggered one ([CR 605.1b]),
    /// such as Mana Flare's. An effect that replaces the mana a permanent produces, as Mana
    /// Reflection's does, is no mana ability. A permanent is read with what effects gave it and
    /// took from it. The layers don't read it, so a static ability can't have it. Moonsilver Key.
    ///
    /// [CR 605.1a]: https://yawgatog.com/resources/magic-rules/#R6051a
    /// [CR 605.1b]: https://yawgatog.com/resources/magic-rules/#R6051b
    HasManaAbility,
    /// A permanent that could produce {C}: Break the Ice's "land that is snow or could produce
    /// {C}" and Obsidian Charmaw's "each land your opponents control that could produce {C}"
    /// (see [CR 106.7]). Its mana abilities' costs and its tapped state don't matter. A card
    /// off the battlefield never passes. The layers don't read it, so a static ability of a
    /// permanent can't have it.
    ///
    /// [CR 106.7]: https://yawgatog.com/resources/magic-rules/#R1067
    CouldProduceColorless,
    /// "Historic" ([CR 700.6]): "The term historic refers to an object that has the legendary
    /// supertype, the artifact card type, or the Saga subtype." It is read of a permanent, a spell
    /// or a card in any zone, as [`Filter::Types`] and [`Filter::Supertypes`] are, and an object
    /// with several of the three is no more historic than one with one ([`Filter::is_historic`]).
    /// Jhoira, Weatherlight Captain's "whenever you cast a historic spell", Samwise Gamgee's
    /// "target historic card from your graveyard" and Sanctum Spirit's "discard a historic card".
    ///
    /// [CR 700.6]: https://yawgatog.com/resources/magic-rules/#R7006
    Historic,
    /// Is on this side of a block with one of these objects, as blockers were declared
    /// ([CR 509.1a]): "The defending player chooses which creatures they control, if any, will
    /// block. ... For each of the chosen creatures, the defending player chooses one creature for
    /// it to block". Battle-Scarred Goblin's "each creature blocking it", Whip Vine's "target
    /// creature with flying blocked by this creature" and Cromat's "target creature blocking or
    /// blocked by Cromat" ([`CombatSide`]).
    ///
    /// The relation ends as either creature is removed from combat ([CR 506.4]): "A creature
    /// that's removed from combat stops being an attacking, blocking, blocked, and/or unblocked
    /// creature." When one of them leaves the battlefield instead, an ability that asks about it
    /// reads what it was as it left ([CR 608.2h]): "if it's no longer in that zone ... the effect
    /// uses the object's last known information." So Abu Ja'far, whose ability triggers as it
    /// dies, destroys what was blocking it or blocked by it then, and spares a creature that had
    /// already been removed from combat.
    ///
    /// A target, the subject of a "dies" trigger, the source of damage and a static ability read
    /// it of [`crate::Objects::This`] alone. The instructions of a resolving spell or ability read
    /// it of any object they name, as they read [`Filter::OneOf`] ([`Filter::compares_names`]).
    ///
    /// [CR 506.4]: https://yawgatog.com/resources/magic-rules/#R5064
    /// [CR 509.1a]: https://yawgatog.com/resources/magic-rules/#R5091a
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    InCombatWith(CombatSide, &'static crate::Objects),
    /// Has this exact number of colors ([CR 105.2a], [CR 105.2b]): Niv-Mizzet, Supreme's "that's
    /// exactly two colors" (`ColorCount(2)`). Read of the object's colors after
    /// characteristic-defining abilities and continuous effects, as [`Filter::Multicolored`] is.
    ///
    /// [CR 105.2a]: https://yawgatog.com/resources/magic-rules/#R1052a
    /// [CR 105.2b]: https://yawgatog.com/resources/magic-rules/#R1052b
    ColorCount(u8),
    /// Is a permanent whose protector is one of these players ([CR 310.9e]): "If a rule or effect
    /// refers to the player who protects a battle, it means the player who is that battle's
    /// protector." Joyful Stormsculptor's "each battle they protect" is this with
    /// [`Filter::Types`] of [`Types::BATTLE`] and [`Players::EachOpponent`], and Rampaging
    /// Raptor's "battle that player protects" with [`Players::ThatPlayer`], which only a target
    /// of a triggered ability may say ([`Filter::reads_carried_player`]). A permanent that stops
    /// being a battle keeps its protector (see CR 310.9g), so the filter beside this one says
    /// "battle". The layers don't watch it, so no static ability can have it.
    ///
    /// [CR 310.9e]: https://yawgatog.com/resources/magic-rules/#R3109e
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
    /// "That was activated this turn", as Cut Short says of a planeswalker: one of its activated
    /// abilities was activated this turn, a loyalty ability or any other, by any player
    /// ([CR 602.2]): "To activate an ability is to put it onto the stack and pay its costs, so
    /// that it will eventually resolve and have its effect." Whether the ability resolved, and
    /// whether the permanent still has it, doesn't matter. A mana ability counts only if it was a
    /// planeswalker's, since noting each land tapped for mana would fill the store.
    ///
    /// [CR 602.2]: https://yawgatog.com/resources/magic-rules/#R6022
    ActivatedThisTurn,
    /// Has a card type in common with one of these objects, which the resolution names
    /// ([CR 205.2b]): "Some objects have more than one card type ... Such objects satisfy the
    /// criteria for any effect that applies to any of their card types." Supertypes and subtypes
    /// don't count. Baral and Kari Zev's "a spell ... that shares a card type with it", of
    /// [`crate::Objects::TriggeredOn`], in the [`crate::CastTerms::spell`] of a cast offered as
    /// the ability resolves. A spell that has left the stack is read as it last was, and so are a
    /// target the resolution moved, also as [`crate::Objects::Each`], and what it sacrificed
    /// ([`crate::Objects::Sacrificed`]), as Chaotic Transformation needs. Conditions, instructions
    /// ([`Filter::compares_names`]) and permissions to cast from a library pass those types as X.
    ///
    /// [CR 205.2b]: https://yawgatog.com/resources/magic-rules/#R2052b
    SharesCardTypeWith(&'static crate::Objects),
    /// Has a creature type in common with one of these objects (see CR 205.3m), as named by a
    /// resolution (one that left is read as last known, CR 608.2h), a static ability ("equipped
    /// creature") or a graveyard cast trigger ([`Filter::shares_type_with_graveyard`]).
    SharesCreatureTypeWithObjects(&'static crate::Objects),
    /// Has a color in common with one of these objects (CR 105.2), named by a resolution or static.
    SharesColorWithObjects(&'static crate::Objects),
    /// Has one of these qualities in common with one of these objects ([`SharedQuality`]).
    SharesOneOf(&'static &'static [SharedQuality], &'static crate::Objects),
    /// Could be every target of this spell: "that spell could target" (see CR 707.10c).
    CouldBeTargetedBy(&'static crate::Objects),
    /// Is an Aura that could enchant one of these: "that could enchant it" ([`could_enchant`]).
    CouldEnchant(&'static crate::Objects),
    /// Could be enchanted by every one of these Auras ([`enchantable_by_all`]).
    EnchantableByAll(&'static crate::Objects),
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
    Goaded, // By anyone (see CR 701.15b).
}

mod builders;
mod carried;
mod cast;
mod chosen;
mod colors;
mod combat_side;
mod crewed;
mod damaged;
mod last_known;
mod other_auras;
mod queries;
mod shared_quality;
mod source_quality;
pub mod stat;

pub use builders::*;
pub use combat_side::CombatSide;
pub use shared_quality::SharedQuality;
pub use stat::{Stat, StatValue};
