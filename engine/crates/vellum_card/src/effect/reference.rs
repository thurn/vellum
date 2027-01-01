//! References: which objects and which players an instruction means.

use crate::cost::CostAction;
use crate::effect::Amount;
use crate::filter::Filter;
use crate::ids::Zone;
use crate::index::SpecIx;

mod players;
mod resolution;

pub use players::{Players, Recipients};

/// Which objects: none, one or several
/// ([CR 109.1](https://yawgatog.com/resources/magic-rules/#R1091)): "An object is an ability
/// on the stack, a card, a copy of a card, a token, a spell, a permanent, or an emblem."
///
/// An instruction acts on each of them. One that has left the zone the instruction expects
/// it in is not acted on, but what the effect needs to know of it is still known
/// ([CR 608.2h](https://yawgatog.com/resources/magic-rules/#R6082h)): "if it's no longer in
/// that zone, or if the effect has moved it from a public zone to a hidden zone, the effect
/// uses the object's last known information."
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Objects {
    /// The object the ability is on, or the spell itself: "this creature", "this spell"
    /// ([CR 201.5](https://yawgatog.com/resources/magic-rules/#R2015)): "Text that refers to
    /// the object it's on by name means just that particular object".
    This,
    /// What was chosen for the `n`th instance of the word "target", counting from 0
    /// ([CR 115.1](https://yawgatog.com/resources/magic-rules/#R1151)): "The targets are
    /// object(s) and/or player(s) the spell or ability will affect." Only those still legal
    /// ([CR 608.2b](https://yawgatog.com/resources/magic-rules/#R6082b)): "A target that's no
    /// longer in the zone it was in when it was targeted is illegal."
    Target(SpecIx),
    /// The object this one is attached to: "enchanted creature", "equipped creature"
    /// ([CR 303.4b](https://yawgatog.com/resources/magic-rules/#R3034b)): "The object or
    /// player an Aura is attached to is called enchanted." Nothing while this is attached to
    /// nothing. Of an activated or triggered ability whose source has left the battlefield,
    /// as Path to Redemption's "Sacrifice this Aura: Exile enchanted creature", what the
    /// source was attached to as it left
    /// ([CR 608.2h](https://yawgatog.com/resources/magic-rules/#R6082h)): "if it's no longer
    /// in that zone ... the effect uses the object's last known information."
    AttachedTo,
    /// What each of those permanents is attached to: "that creature" of "if enchanted Equipment
    /// is attached to a creature, destroy that creature"
    /// ([CR 301.5](https://yawgatog.com/resources/magic-rules/#R3015)): "Some artifacts have the
    /// subtype “Equipment.” An Equipment can be attached to a creature." Read where the inner
    /// objects are now, so one attached to nothing names nothing.
    AttachedToOf(&'static Objects),
    /// The permanent whose ability created this token, named in the token's own
    /// characteristic-defining ability ([CR 201.5a](https://yawgatog.com/resources/magic-rules/#R2015a)):
    /// "The ability granted to the token only looks at the Gutter Grime that created the token".
    /// A copy of the token names the same permanent. Nothing once that permanent has left the
    /// battlefield (see CR 400.7), or for a token that no permanent created.
    Creator,
    /// What the instruction before acted on: "it", "them", "that card", "those tokens" (the
    /// [module](crate::effect) says which instruction that is).
    Those,
    /// All options tied for the highest positive total, once each ([CR 701.38a], [CR 400.7]).
    /// Read inside the `then` body of a ballot such as [`crate::ChoiceEffect::VoteForCards`],
    /// including through nested effects, using each voted card's stable identity.
    ///
    /// [CR 701.38a]: https://yawgatog.com/resources/magic-rules/#R70138a
    /// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
    VoteLeaders,
    /// The card an [`crate::Effect::RevealUntil`] stopped at, the last of [`Objects::Those`]:
    /// "that card" in "reveal cards from the top of your library until you reveal a basic land
    /// card. Put that card into your hand". Nothing after any other instruction, and nothing
    /// when no revealed card matched.
    LastOfThose,
    /// "Each creature that had counters put on it this way": of what the
    /// [`crate::Effect::AddCounters`] before names, those it put counters on. One that
    /// couldn't get them is among [`Objects::Those`] and not among these (see [CR 122.1]).
    /// Nothing after any other instruction.
    ///
    /// [CR 122.1]: https://yawgatog.com/resources/magic-rules/#R1221
    GotCounters,
    /// "The cards looked at" and "the rest": cards from the last look in this resolution
    /// that are still the same objects in a library (see CR 400.7 and CR 701.20d).
    LookedAt,
    /// "The sacrificed creature": what the last instruction of this effect to sacrifice anything
    /// sacrificed, however many instructions have followed it, as Venom, Lethal Protector's
    /// "draw X cards, then you may put a permanent card with mana value X or less from your
    /// hand onto the battlefield, where X is the sacrificed creature's mana value" says. Its
    /// power, toughness, mana value and counters are what they last were on the battlefield
    /// ([CR 608.2h]): "if it's no longer in that zone, or if the effect has moved it from a
    /// public zone to a hidden zone, the effect uses the object's last known information."
    /// What a cost sacrificed is [`Objects::Paid`].
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    Sacrificed,
    /// "[Cards] put into a graveyard this way" of an effect that destroyed permanents, however
    /// many instructions have followed: the cards that a destroy instruction of this resolution
    /// put into a graveyard ([CR 400.7j]): "If an effect causes an object to move to a public
    /// zone, other parts of that effect can find that object." A permanent that stayed, one a
    /// replacement effect sent elsewhere and a token are none of them, nor is a card that has
    /// left the graveyard since. [`Objects::Those`] names what the last instruction alone did.
    /// Zero Point Ballad's "return a creature card put into a graveyard this way to the
    /// battlefield", after "You lose X life."
    ///
    /// [CR 400.7j]: https://yawgatog.com/resources/magic-rules/#R4007j
    DestroyedBySpell,
    /// "If an ability of a [permanent] is countered this way, that permanent": the sources of
    /// the abilities the preceding [`crate::Effect::Counter`] countered that are still the
    /// same permanents on the battlefield (see [CR 701.6a]): "To counter a spell or ability
    /// means to cancel it, removing it from the stack." A countered spell has no such source,
    /// and neither has an ability that can't be countered. Tishana's Tidebinder.
    ///
    /// [CR 701.6a]: https://yawgatog.com/resources/magic-rules/#R7016a
    CounteredSources,
    /// "That artifact" of an instruction apart from the counter itself: the sources of the
    /// abilities the preceding [`crate::Effect::Counter`] tried to counter that are still the
    /// same permanents on the battlefield, whether or not each was countered. An ability that
    /// can't be countered stays on the stack, and the rest of the effect still happens
    /// ([CR 101.3]): "Any part of an instruction that's impossible to perform is ignored."
    /// Ouphe Vandals.
    ///
    /// [CR 101.3]: https://yawgatog.com/resources/magic-rules/#R1013
    SourcesToCounter,
    /// "Creatures tapped this way": what the instructions to tap of this resolution tapped,
    /// however many instructions have followed them. A permanent that was tapped already is
    /// none of them ([CR 701.26a]): "Only untapped permanents can be tapped." Only those still
    /// the objects that were tapped are named (see CR 400.7). Suppression Ray chooses among
    /// them after a payment.
    ///
    /// [CR 701.26a]: https://yawgatog.com/resources/magic-rules/#R70126a
    Tapped,
    /// "Those cards" of an instruction to mill, however many instructions have followed it:
    /// what the last [`crate::Effect::Mill`] of this resolution milled, of all its players
    /// together, while each is still in the graveyard or in exile ([CR 701.17c]): "An effect
    /// that refers to a milled card can find that card in the zone it moved to from the
    /// library, as long as that zone is a public zone." Ripples of Undeath's "put a card from
    /// among those cards into your hand", after a payment.
    ///
    /// [CR 701.17c]: https://yawgatog.com/resources/magic-rules/#R70117c
    Milled,
    /// "Cards you discarded this way", however many instructions have followed: what the last
    /// instruction to discard of this resolution discarded, while each is still in a
    /// graveyard or in exile (see CR 701.17c, which finds a card in the public zone it moved
    /// to). One that madness cast, or that has moved on, is a new object (see CR 400.7).
    Discarded,
    /// "The card you discarded", "a card they discarded": what those players discarded in the last
    /// instruction to discard of this resolution. [`Objects::Discarded`] is the cards of every
    /// player together, and this tells whose each was, also where a shared graveyard leaves them no
    /// owner. Each is read wherever the discard put it, so also once a replacement effect exiled it
    /// or put it onto the battlefield (see [CR 400.7j]): "If an effect causes an object to move to a
    /// public zone, other parts of that effect can find that object." Nothing for a player who had
    /// no card to discard. Creeping Dread.
    ///
    /// [CR 400.7j]: https://yawgatog.com/resources/magic-rules/#R4007j
    DiscardedBy(&'static Players),
    /// "The moved group indexed by the player who chose it": "the creature they exiled", "the
    /// nonland card they exiled". The cards the exile instructions of this resolution exiled for
    /// those players that are still in exile: for the player an [`crate::Effect::ForEachPlayer`]
    /// was being done for, and otherwise for the player who controlled each permanent as it
    /// left, who chose it. Their power is what it last was on the battlefield (CR 608.2h).
    /// Olórin's Searing Light, Guff Rewrites History.
    MovedForPlayer(&'static Players),
    /// "That card", "it": the one object an [`crate::Effect::ForEachObject`] is being done for,
    /// as [`Players::ThatPlayer`] is the player of an [`crate::Effect::ForEachPlayer`]. Nothing
    /// outside one.
    Each,
    /// What the ability's trigger event was about: "that card", "that spell", "that creature"
    /// ([CR 603.2](https://yawgatog.com/resources/magic-rules/#R6032)): "Whenever a game
    /// event or game state matches a triggered ability's trigger event, that ability
    /// automatically triggers." The object as the event left it: one that has changed zones
    /// since is a new object (see CR 400.7), and this is nothing.
    TriggeredOn,
    /// [`Objects::TriggeredOn`] while it is in its owner's `zone`: "that card from your
    /// graveyard". A discarded card that a replacement effect put somewhere else (see CR 614.1a)
    /// is not in the graveyard, and this is nothing.
    TriggeredOnIn(Zone),
    /// "That artifact or creature": the permanent the spell that made the ability trigger targeted
    /// then (see CR 603.2), read as it last existed once it has left. Only for a trigger on
    /// casting a spell that targets one permanent ([`crate::Filter::Targets`] with `only`).
    TriggeringSpellTarget,
    /// "That Archer": the source of the damage to a permanent that the ability triggered on
    /// ([`crate::DealtTo::Permanent`]), read as it last existed once it has left.
    TriggeredDealer,
    /// "This card" in its owner's `zone`: the object the ability is on while it is there, or
    /// the new object it became by moving there, as an Aura put into the graveyard once the
    /// creature it enchanted has died ([CR 400.7f]): "Abilities that trigger when an enchanted
    /// permanent leaves the battlefield can find the new object that each Aura enchanting that
    /// permanent became in its owner's graveyard if it was put into that graveyard at the same
    /// time the enchanted permanent left the battlefield." Nothing once the card has moved
    /// again. Avatar Destiny returns itself with it.
    ///
    /// [CR 400.7f]: https://yawgatog.com/resources/magic-rules/#R4007f
    ThisIn(Zone),
    /// The permanent whose static ability gave this activated ability to the object it is on,
    /// as an Equipment names itself in the ability it grants ([CR 201.5a]): "If an ability's
    /// effect grants another ability to an object, and that second ability refers to that
    /// first ability's source by name, the name refers only to the specific object which is
    /// that first ability's source." Trusty Boomerang's "Return Trusty Boomerang to its
    /// owner's hand". Kept as the ability is activated, and nothing once that permanent has
    /// left the battlefield or where no permanent granted the ability, except as a source of
    /// damage, which is then read as that permanent last existed
    /// ([CR 608.2h](https://yawgatog.com/resources/magic-rules/#R6082h)).
    ///
    /// [CR 201.5a]: https://yawgatog.com/resources/magic-rules/#R2015a
    Granter,
    /// "The cards exiled with this": those in exile that an ability of this object exiled,
    /// linked to it ([`crate::Effect::ExileLinked`];
    /// [CR 607.2a](https://yawgatog.com/resources/magic-rules/#R6072a)): "The second ability
    /// refers only to cards in the exile zone that were put there as a result of an
    /// instruction to exile them in the first ability." Known whether or not this is still
    /// where it was.
    ExiledWithThis,
    /// "The last creature card exiled with it", of [`Objects::ExiledWithThis`]. Duplicant.
    LastExiledCreatureWithThis,
    /// "Cards exiled this way": those the exile instructions of this resolution have put into
    /// exile that are still there.
    ExiledThisWay,
    /// "Cards put into your graveyard this way": those the library-to-graveyard instructions of
    /// this resolution have put into a graveyard that are still there.
    PutIntoGraveyardThisWay,
    /// "All tokens created this way": the tokens that the instructions of this resolution to
    /// create tokens or token copies have created, those still on the battlefield. A token that
    /// has left is a new object, or none (see CR 111.7). Stangg, Echo Warrior sacrifices its twin
    /// and the copies of its Auras and Equipment together.
    CreatedThisWay,
    /// The top `count` cards of each named player's library: "the top three cards", "the top
    /// X cards of your library, where X is one plus the mana value of the sacrificed
    /// artifact" (Memorial Vault). The amount is read once, as the instruction applies (see
    /// CR 608.2h), and a library with fewer cards gives them all.
    LibraryTop {
        players: &'static Players,
        count: &'static Amount,
    },
    /// The bottom `count` cards of each named player's library: "that many cards from the
    /// bottom of your library" (The Temporal Anchor). The amount is read once, as the
    /// instruction applies (see CR 608.2h), and a library with fewer cards gives them all.
    LibraryBottom {
        players: &'static Players,
        count: &'static Amount,
    },
    /// "All but the bottom card of each opponent's library" (Jace, Reality Sculptor): each named
    /// player's library without its bottom `count` cards, nothing where it holds no more.
    AllButLibraryBottom {
        players: &'static Players,
        count: u8,
    },
    /// "The top two cards of your graveyard": the cards put last into the graveyard of the
    /// ability's controller, this many or as many as there are ([CR 404.2]). Every instruction
    /// reads them again: once one of two is exiled, "the other one" is the top card alone.
    /// Phyrexian Grimoire.
    ///
    /// [CR 404.2]: https://yawgatog.com/resources/magic-rules/#R4042
    TopOfYourGraveyard(u8),
    /// "The top creature card of your graveyard": in each named player's graveyard, the card
    /// put there last among those the filter accepts, passing over the others, or nothing if it
    /// accepts none ([CR 404.2]). Nobody chooses it. With [`Filter::Any`] it is the top card,
    /// whatever it is.
    ///
    /// [CR 404.2]: https://yawgatog.com/resources/magic-rules/#R4042
    GraveyardTop {
        players: &'static Players,
        filter: Filter,
    },
    /// "The bottom card of target player's graveyard": the card that has been in each named
    /// player's graveyard longest ([CR 404.2]). Phyrexian Furnace.
    ///
    /// [CR 404.2]: https://yawgatog.com/resources/magic-rules/#R4042
    GraveyardBottom(&'static Players),
    /// The permanents the filter accepts that were attached to this object as it last existed
    /// on the battlefield: "an Equipment that was attached to Zack Fair", read after Zack Fair
    /// was sacrificed for the ability's cost
    /// ([CR 608.2h](https://yawgatog.com/resources/magic-rules/#R6082h)): "if it's no longer in
    /// that zone ... the effect uses the object's last known information." Only those still on
    /// the battlefield are named. Nothing while this object has not left it.
    WasAttachedToThis(&'static Filter),
    /// The permanents the filter accepts that were attached to the `n`th target, also once it
    /// has left the battlefield: "destroy target creature ... You gain control of all Equipment
    /// that were attached to it"
    /// ([CR 608.2h](https://yawgatog.com/resources/magic-rules/#R6082h)): "if it's no longer in
    /// that zone ... the effect uses the object's last known information." A target that
    /// stayed, as an indestructible one does, names what is attached to it now. Only those
    /// still on the battlefield are named.
    WasAttachedToTarget(SpecIx, &'static Filter),
    /// What the `n`th target is attached to, or was as it left the battlefield: "Destroy target
    /// Equipment. If that Equipment was attached to a creature, [this] deals 2 damage to that
    /// creature" (see CR 608.2h). Nothing for one that was attached to nothing.
    HostOfTarget(SpecIx),
    /// "The other": of the two cards exiled with this, the one that doesn't have the name of
    /// the card that the trigger event was about, or the second where both have it, as
    /// "Whenever a player casts a card, if it has the same name as one of the cards exiled
    /// with this artifact, you may copy the other" means. Nothing unless some card exiled with
    /// this has that name.
    OtherExiledWithThis,
    /// The creatures these blockers blocked this combat, even if the block has ended.
    BlockedEarlierBy(&'static Objects),
    /// "Creatures banded with [these]": the other members of the bands these were declared attacking
    /// in, without these ([CR 702.22e]): "Once an attacking band has been announced, it lasts for the
    /// rest of combat, even if something later removes banding or 'bands with other' from one or
    /// more of the creatures in the band." Urza's Engine.
    ///
    /// [CR 702.22e]: https://yawgatog.com/resources/magic-rules/#R70222e
    BandedWith(&'static Objects),
    /// The creatures on the battlefield that these creatures blocked, or that blocked them, at any
    /// time this turn, also in an earlier combat and once the block or these creatures are gone:
    /// "all creatures that blocked or were blocked by it this turn". Gaze of the Gorgon.
    BlockedOrWasBlockedByThisTurn(&'static Objects),
    /// "All creatures that were blocked by [these creatures] this turn": the attackers alone, where
    /// [`Objects::BlockedOrWasBlockedByThisTurn`] also names what blocked these creatures. An
    /// earlier combat counts, and so does a block that has ended. Nothing once the blocker has left
    /// the battlefield. Glyph of Reincarnation.
    BlockedThisTurnBy(&'static Objects),
    /// Objects in the set except those the preceding instruction acted on.
    ///
    /// In an amount of a static ability, "those" is each permanent the ability affects: "gets +X/+0,
    /// where X is the number of other Skeletons you control" leaves out the Skeleton that gets it.
    ExceptThose(&'static Objects),
    /// Objects in the set except those the preceding instruction took from the battlefield under
    /// the control of these players, as [`crate::Amount::ThoseOf`] counts them: "another
    /// permanent card" after "each player sacrifices a creature", where only the permanent you
    /// sacrificed is ruled out. A card of yours that another player controlled and sacrificed
    /// stays in the set. Deadly Brew.
    ExceptThoseOf(&'static Objects, &'static Players),
    /// The members of a set that pass a filter, read for the ability's controller: "a
    /// creature card from among them" of the cards just revealed from the top of a library,
    /// so a creature card below them is not among the choices.
    Matching(&'static Objects, Filter),
    /// "That creature" of an Aura that put a creature onto the battlefield: the permanents an
    /// ability of this object put there and said so ([`crate::effect::PutOnto::linked`]), as
    /// Animate Dead's delayed ability sacrifices. Known whether or not this is still where it
    /// was, as long as no new object has arrived in its place.
    PutOntoBattlefieldWithThis,
    /// "The Borg assimilated with this Saga": each permanent on the battlefield that an ability of
    /// this object assimilated ([`crate::Effect::Assimilate`], [CR 701.72c]): "These abilities are
    /// linked; the second refers only to permanents that have been assimilated due to the first."
    /// It is all of them where a copied ability assimilated several, whatever each is now and
    /// whoever controls it. One that left the battlefield and returned is a new object
    /// (see CR 400.7), so it is not among them. The Best of Both Worlds.
    ///
    /// [CR 701.72c]: https://yawgatog.com/resources/magic-rules/#R70172c
    AssimilatedWithThis,
    /// "A creature dealt damage by this creature this turn [that] died": each card that is in a
    /// graveyard since the creature it was died this turn, where this object, as the same object it is
    /// now, had dealt damage to that creature this turn ([CR 700.4], [CR 608.2i]). The damage may be of
    /// any kind, and need not be what the creature died of. A token leaves no card, and a card that
    /// left the graveyard is a new object, also once it is back there (see CR 400.7). The set is read
    /// as it is asked for, so a creature that died since the ability triggered is in it. An ability
    /// of this object still finds them once it has left. Krovikan Vampire.
    ///
    /// [CR 608.2i]: https://yawgatog.com/resources/magic-rules/#R6082i
    /// [CR 700.4]: https://yawgatog.com/resources/magic-rules/#R7004
    DiedThisTurnDamagedByThis,
    /// "A land that a mire counter was put onto with this artifact but that a mire counter has not
    /// been removed from with this artifact": the permanents that this object put a counter of the
    /// kind on ([`crate::Effect::AddCounters`]), and from which it has removed no counter of that
    /// kind since ([`crate::CounterEffect::RemoveCounters`]). Counters that something else put or removed
    /// change nothing. An ability of this object still finds them once it has left (see
    /// [CR 607.2a]), a new object in its place finds none, and a permanent that left the
    /// battlefield is not among them (see CR 400.7). A delayed ability of a step that names them
    /// ends for good once there are none. A face names one kind. Cyclopean Tomb.
    ///
    /// [CR 607.2a]: https://yawgatog.com/resources/magic-rules/#R6072a
    NotedByThisStill(crate::CounterKind),
    /// "Each creature that convoked it": the creatures on the battlefield that were tapped to
    /// pay for this spell's convoke cost ([CR 702.51a]): "For each colored mana in this spell's
    /// total cost, you may tap an untapped creature of that color you control rather than pay
    /// that mana. For each generic mana in this spell's total cost, you may tap an untapped
    /// creature you control rather than pay that mana." Known whether or not this permanent is
    /// still on the battlefield; a creature that left the battlefield is no longer among them. A
    /// count of them ([`crate::Amount::Count`]) is of every creature that convoked it, those that
    /// have left too.
    ///
    /// [CR 702.51a]: https://yawgatog.com/resources/magic-rules/#R70251a
    Convoked,
    /// "Cards in your hand drawn this turn": the cards in the named players' hands that they
    /// drew this turn ([CR 121.1](https://yawgatog.com/resources/magic-rules/#R1211)): "A player
    /// draws a card by putting the top card of their library into their hand." A card put into a
    /// hand any other way was not drawn, nor was one that left the hand and came back (CR 400.7).
    DrawnThisTurn(&'static Players),
    /// The cards these players revealed in this resolution, by [`crate::Effect::Reveal`] or by a
    /// [`crate::Effect::RevealUntil`] that leaves them in the library: "the revealed cards"
    /// ([CR 701.20a](https://yawgatog.com/resources/magic-rules/#R70120a)): "To reveal a card,
    /// show that card to all players for a brief time." Each player revealed their own top card.
    /// Parker Luck's "the card revealed by the other player" is this of [`Players::EachOther`], and "the card
    /// they revealed" is this of the players themselves. Only the instructions after it read it.
    RevealedBy(&'static Players),
    /// Each card revealed in this resolution with a name its player chose in it. Conundrum Sphinx.
    RevealedAsNamed,
    /// The objects a delayed triggered ability carries from the effect that created it
    /// ([`crate::Effect::Delay`]): "that card" in "return that card to the battlefield at the
    /// beginning of the next end step". Each object must still be where it was when the delayed
    /// ability was created
    /// ([CR 603.7c](https://yawgatog.com/resources/magic-rules/#R6037c)): "if that object is
    /// no longer in the zone it's expected to be in at the time the delayed triggered ability
    /// resolves, the ability won't affect it."
    ///
    /// In a "whenever one or more permanents enter" ability, all the permanents that entered
    /// ([`crate::Trigger::batched`]), as in "for each of them, create a tapped token that's a copy
    /// of it" (Kambal, Profiteering Mayor). [`crate::Effect::CreateCopies`] copies one that has
    /// left since as it last existed; any other instruction acts on those still there.
    ///
    /// In a "whenever you cast a spell that targets ..." ability, the permanents among that spell's
    /// targets, all of them, "those permanents". They are checked again as the ability resolves
    /// ([CR 603.4]): "If the ability triggers, it checks the stated condition again as it
    /// resolves." So they are the spell's targets then, or those it had as it left the stack, and
    /// one that has left the battlefield is none of them. Orvar, the All-Form.
    ///
    /// [CR 603.4]: https://yawgatog.com/resources/magic-rules/#R6034
    ///
    /// In a "whenever [subject] blocks or becomes blocked by a [filter] creature" ability, the
    /// subject, beside the other creature ([`Objects::TriggeredOn`]): "destroy both creatures".
    /// Dead-Iron Sledge.
    Carried,
    /// The carried objects the delayed triggered ability's controller still controls.
    CarriedYouControl,
    /// The first of the carried objects, or the others ([`CarriedPart`]). The
    /// [`crate::Effect::Delay`] that makes the ability names them in an [`Objects::And`]: the first,
    /// and then all that the instruction before it exiled, the first among them. Without the first
    /// among them no ability is made.
    CarriedPart(CarriedPart),
    /// Every object in a zone that passes a filter, read for the ability's controller: "all
    /// creatures", "each artifact you control", "the cards in your graveyard". An effect
    /// means permanents unless it says otherwise
    /// ([CR 609.2](https://yawgatog.com/resources/magic-rules/#R6092)), so the zone is said.
    All { zone: Zone, filter: Filter },
    /// The cards in a zone each player has one of, of the players named, that pass a filter:
    /// "target opponent's hand", "a nonland card from it", "that player's graveyard"
    /// ([CR 400.1](https://yawgatog.com/resources/magic-rules/#R4001)): "Each player has their
    /// own library, hand, and graveyard." On the battlefield this selects permanents the
    /// named players control. The filter is read for the ability's controller.
    InZoneOf {
        zone: Zone,
        players: &'static Players,
        filter: Filter,
    },
    /// Every card in several zones of these players, as one set: "their hand and
    /// graveyard". Zones each player has one of
    /// ([CR 400.1](https://yawgatog.com/resources/magic-rules/#R4001)): "Each player has
    /// their own library, hand, and graveyard." One zone is [`Objects::InZoneOf`].
    CardsIn {
        players: &'static Players,
        zones: &'static [Zone],
    },
    /// Every card that isn't on the battlefield, every spell and every permanent that passes
    /// a filter, read for the ability's controller: "all cards that aren't on the
    /// battlefield, spells, and permanents", in every zone at once. Only a static ability's
    /// continuous effect says it ([`crate::LayerSpec::affected`]), and that effect applies
    /// to an object wherever it is ([CR 611.3b]): "The effect applies at all times that the
    /// permanent generating it is on the battlefield or the object generating it is in the
    /// appropriate zone." The filter reads "you control" of a card that isn't a permanent or
    /// spell as "you own" ([CR 108.4a]): "If anything asks for the controller of a card that
    /// doesn't have one (because it's not a permanent or spell), use its owner instead."
    ///
    /// [CR 611.3b]: https://yawgatog.com/resources/magic-rules/#R6113b
    /// [CR 108.4a]: https://yawgatog.com/resources/magic-rules/#R1084a
    Everywhere(Filter),
    /// What paying the cost of the spell or ability did this to: "the sacrificed creature",
    /// "the exiled card", "the revealed card"
    /// ([CR 608.2k](https://yawgatog.com/resources/magic-rules/#R6082k)): "If an ability's
    /// effect refers to a specific untargeted object that has been previously referred to by
    /// that ability's cost or trigger condition, it still affects that object even if the
    /// object has changed characteristics." What a cost moved is known as it last was
    /// (CR 608.2h).
    ///
    /// The stack entry of the spell or ability keeps the one object its cost chose. A card table
    /// refuses a definition that names what a cost took where the engine keeps nothing
    /// (`vellum_kernel`'s `Unpayable::Named`).
    Paid(CostAction),
    /// "The exiled cards": the cards that paying this spell or ability's own cost moved to exile,
    /// read as the objects they became in exile (see [CR 400.7] and [CR 608.2k]). One that has
    /// left exile since is a new object and is no longer named. Coin of Fate.
    ///
    /// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
    /// [CR 608.2k]: https://yawgatog.com/resources/magic-rules/#R6082k
    ExiledForThisCost,
    /// The objects of a set but the one the ability is on: "each other creature", "other
    /// enchantments you control" ([CR 109.1]): "An object is an ability on the stack, a card,
    /// a copy of a card, a token, a spell, a permanent, or an emblem." So a permanent is never
    /// "other" than itself, and a static ability of one that is "each other [filter]" leaves
    /// it out whatever it becomes.
    ///
    /// [CR 109.1]: https://yawgatog.com/resources/magic-rules/#R1091
    Other(&'static Objects),
    /// "Each of those creatures" after "as long as this creature is paired with another
    /// creature": the object the ability is on and the creature it is paired with by soulbond
    /// (see CR 702.95d), or the object alone while it is unpaired. Wolfir Silverheart,
    /// Silverblade Paladin and Deadeye Navigator.
    Pair,
    /// "The chosen creature": the permanent the ability's object chose as it entered
    /// ([`crate::Rewrite::ChoosePermanent`]), whoever controls it now, for as long as that is the
    /// same object, and also once the object that chose has left the battlefield. The two
    /// abilities are linked ([CR 607.2d]): "The second ability refers only to a choice made as a
    /// result of the first ability." A player sacrifices it only while they control it.
    /// Tyrannical Pitlord.
    ///
    /// [CR 607.2d]: https://yawgatog.com/resources/magic-rules/#R6072d
    ChosenPermanent,
    /// The objects of both sets, acted on together: "return this card and target land card from
    /// your graveyard to the battlefield tapped" (Sandman, Shifting Scoundrel). One instruction
    /// moves them at the same time. With its only target illegal, the ability doesn't resolve
    /// ([CR 608.2b]): "If all its targets, for every instance of the word “target,” are now
    /// illegal, the spell or ability doesn't resolve." So this card stays where it is too.
    ///
    /// [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b
    And(&'static Objects, &'static Objects),
}

impl Objects {
    /// Whether these are permanents that each are attacking, as "each attacking creature" is.
    /// A modification of them may read [`Players::DefendingPlayer`] for each (CR 508.5).
    pub const fn are_all_attacking(&self) -> bool {
        let Objects::All { filter, .. } = self else {
            return false;
        };
        if let Filter::All(filters) = filter {
            let mut i = 0;
            while i < filters.len() {
                if matches!(filters[i], Filter::Attacking) {
                    return true;
                }
                i += 1;
            }
        }
        matches!(filter, Filter::Attacking)
    }

    /// Whether it is every card in the hand of the players it names, as "exile your hand" says. A
    /// player may choose to do something to their hand that holds no card, and has then done it.
    pub const fn is_whole_hand(&self) -> bool {
        matches!(
            self,
            Objects::InZoneOf {
                zone: Zone::Hand,
                filter: Filter::Any,
                ..
            }
        )
    }
}

/// Which of the objects a delayed triggered ability carries ([`Objects::CarriedPart`]). The effect
/// that makes the ability names one object and then others, all moved together: "Exile enchanted
/// creature and all Auras attached to it. At the beginning of the next end step, return that card to
/// the battlefield." Flickerform.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CarriedPart {
    /// "That card": the one named first, while it is the object it was. With it gone, nothing.
    First,
    /// "The other cards exiled this way": each of the rest that is the object it was.
    Others,
}

impl CarriedPart {
    /// The part that is not this one.
    #[must_use]
    pub const fn other(self) -> CarriedPart {
        match self {
            CarriedPart::First => CarriedPart::Others,
            CarriedPart::Others => CarriedPart::First,
        }
    }
}
