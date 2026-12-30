//! [`KeywordEffect`]: the instructions that a keyword ability, a keyword action or a
//! predefined token type defines, reached through [`Effect::Keyword`].
//!
//! Each walker of [`Effect`] has one arm for [`Effect::Keyword`], which calls a method here,
//! so that adding a variant touches this file, its rendering and its interpreter only.

mod asks;
mod created;
mod does;
pub(super) mod each_player;
mod helpers;
mod jace;
mod malformed;
mod next_resolve;
mod operands;
mod placed;
mod started;
mod subject;
mod upkeep;

pub use helpers::CHOOSE_SECTOR;
pub use jace::{EMPOWER_JACE_MOST, JACE_TOKEN, empower_jace};
pub use upkeep::{UpkeepAction, UpkeepLimit};

use crate::CardDef;
use crate::characteristics::{Keywords, Subtype};
use crate::counter::CounterKind;
#[cfg(doc)]
use crate::effect::Effect;
use crate::effect::{Amount, AnteEffect, FaceDownWay, NextTime, Objects, Players};
use crate::filter::Filter;
use crate::ids::Zone;

/// An instruction whose rules a keyword ability, a keyword action or a predefined token type
/// defines (CR 701, CR 702, CR 111.10): bolster, connive, learn, clash, fabricate, exploit,
/// populate, incubate, investigate, endure, creating a token attached to an object, face-down exile, becoming
/// renowned, pairing, suspecting, harnessing, gaining suspend and beholding. And one that few
/// cards say, kept here so that [`Effect`] has no arm for it: protecting a player's next spell.
#[derive(Clone, Copy, Debug)]
pub enum KeywordEffect {
    /// "[Player] discards all [filter] cards with the same name as another card in their hand."
    /// The other card may be any card there, whether `filter` accepts it or not, and all of them
    /// are discarded together. Two or more objects have the same name if they have at least one
    /// name in common ([CR 201.2a]). Hint of Insanity.
    ///
    /// [CR 201.2a]: https://yawgatog.com/resources/magic-rules/#R2012a
    DiscardSharingNames { player: Players, filter: Filter },
    /// "For each colored mana symbol in the milled card's mana cost, [player] adds one mana of
    /// that color", of the card an ability's cost milled ([`crate::CostPart::Mill`]). A hybrid
    /// symbol adds one mana of either of its colors, chosen as the ability resolves. Charmed
    /// Pendant.
    ManaOfMilledSymbols(Players),
    /// "The creature [objects] is paired with" ([CR 702.95b]): the permanents paired by soulbond
    /// with those of `objects`, if any, become [`Objects::Those`] for the next instruction. Joint
    /// Assault's "If it's paired with a creature, that creature also gets +2/+2".
    ///
    /// [CR 702.95b]: https://yawgatog.com/resources/magic-rules/#R70295b
    PairedWith(Objects),
    /// "[Player] bolsters [count]" (CR 701.39a): the player chooses a creature they control
    /// with the least toughness among creatures they control, or tied for it, as the
    /// instruction resolves, and puts `count` +1/+1 counters on it. The choice is not a
    /// target. Sandsteppe Scavenger, Abzan Skycaptain, Dromoka's Gift.
    Bolster { player: Players, count: Amount },
    /// "Exile [cards] face down" (see CR 406.3). Nobody may look at them for it, and only a player
    /// who knew a card before it moved still knows it, as the owner of one from their hand or the
    /// player who searched for it does.
    ExileFaceDown(Objects),
    /// "Exile [cards] face down", linked to the object whose ability it is, whose other abilities
    /// find them among "the cards exiled with this" ([`Objects::ExiledWithThis`]). No player looks
    /// at them ([CR 406.3]): "Cards “exiled face down” can’t be examined by any player except when
    /// instructions allow it." Once the source has left, the cards are linked to nothing
    /// ([CR 607.2a]): the other ability "refers only to cards in the exile zone that were put there
    /// as a result of an instruction to exile them in the first ability." Connecting the Dots.
    ///
    /// [CR 406.3]: https://yawgatog.com/resources/magic-rules/#R4063
    /// [CR 607.2a]: https://yawgatog.com/resources/magic-rules/#R6072a
    ExileFaceDownLinked(Objects),
    /// "[Player] exiles [cards] face down", of cards that `viewer` "may look at ... for as long as
    /// they remain exiled" ([CR 406.3]): "once a player is allowed to look at a card exiled face
    /// down, that player may continue to look at that card until it leaves the exile zone". No one
    /// else may, the player whose cards they are among them. The outcome is the cards that are in
    /// exile. Outrageous Robbery.
    ///
    /// [CR 406.3]: https://yawgatog.com/resources/magic-rules/#R4063
    ExileFaceDownSeenBy { cards: Objects, viewer: Players },
    /// "Exile [cards] face down. You may look at that card for as long as it remains exiled.":
    /// [`KeywordEffect::ExileFaceDownLinked`], for cards that `viewer` may look at as
    /// [`KeywordEffect::ExileFaceDownSeenBy`] says. Jacob Hauken, Inspector and the permanent it
    /// transforms into each say it, and what either exiled stays linked to the one permanent
    /// ([CR 712.15]): "When a double-faced permanent transforms or converts, it doesn't become a
    /// new object."
    ///
    /// [CR 712.15]: https://yawgatog.com/resources/magic-rules/#R71215
    ExileFaceDownLinkedSeenBy { cards: Objects, viewer: Players },
    /// "Exile [permanents] in a face-down pile, shuffle that pile, then cloak them"
    /// ([CR 701.24a]): "To shuffle a library or a face-down pile of cards, randomize the cards
    /// within it so that no player knows their order." So no opponent can tell which cloaked
    /// creature is which card. A token exiled this way does not come back ([CR 111.8]). The
    /// outcome is the permanents cloaked. Expose the Culprit.
    ///
    /// [CR 111.8]: https://yawgatog.com/resources/magic-rules/#R1118
    /// [CR 701.24a]: https://yawgatog.com/resources/magic-rules/#R70124a
    CloakShuffled(Objects),
    /// [`KeywordEffect::CloakShuffled`] followed by "They enter tapped." ([CR 614.1c]): the
    /// permanents cloaked enter tapped. Become Anonymous.
    ///
    /// [CR 614.1c]: https://yawgatog.com/resources/magic-rules/#R6141c
    CloakShuffledTapped(Objects),
    /// "Exile these objects face down, shuffle that pile and manifest its cards": as
    /// [`KeywordEffect::CloakShuffled`], but the cards are manifested, so they have no ward
    /// ([CR 701.40a]): "It becomes a 2/2 face-down creature card with no text, no name, no
    /// subtypes, and no mana cost." A card exiled this way is one that reached exile, so a token
    /// and a card a replacement effect put elsewhere stay where they are. The outcome is the
    /// permanents manifested. Ghastly Conscription.
    ///
    /// [CR 701.40a]: https://yawgatog.com/resources/magic-rules/#R70140a
    ManifestShuffled(Objects),
    /// "Detain [permanents]" ([CR 701.35a]): "Certain spells and abilities can detain a
    /// permanent. Until the next turn of the controller of that spell or ability, that permanent
    /// can’t attack or block and its activated abilities can’t be activated." One that attacks or
    /// blocks already goes on doing so. It starts [`crate::DETAINED`] on each. The outcome is the
    /// permanents detained. Tax Collector.
    ///
    /// [CR 701.35a]: https://yawgatog.com/resources/magic-rules/#R70135a
    Detain(Objects),
    /// "If [from] has [keyword] and [to] doesn't, put a [keyword] counter on [to]. Do the same
    /// for [the other keywords]": each keyword of `keywords` that has a keyword counter is
    /// compared, and the counters are put together ([CR 122.1b]): "A keyword counter on a
    /// permanent or on a card in a zone other than the battlefield causes that object to gain
    /// that keyword." Super-Adaptoid.
    ///
    /// [CR 122.1b]: https://yawgatog.com/resources/magic-rules/#R1221b
    CopyKeywordCounters {
        from: Objects,
        to: Objects,
        keywords: Keywords,
    },
    /// "[That player] ignores this effect until end of turn" ([CR 116.2d]): "Some effects from
    /// static abilities allow a player to take an action to ignore the effect from that ability for
    /// a duration." The player is the one who took the action, the effect's controller, and the
    /// effect ignored is that of the permanent with the ability. It starts [`crate::IGNORED`] on
    /// that permanent. The outcome is the permanent. Only [`crate::Ability::pay_to_ignore`] says it.
    ///
    /// [CR 116.2d]: https://yawgatog.com/resources/magic-rules/#R1162d
    IgnoreThis,
    /// "You may pay [cost] to end this effect." ([CR 116.2c]): "Some effects allow a player to take
    /// an action at a later time, usually to end a continuous effect or to stop a delayed triggered
    /// ability from triggering." The effect is the last one that the same spell or ability started
    /// on this permanent, by an earlier instruction. Whoever controls that spell or ability may pay
    /// at any time they have priority, whoever controls the permanent then. The rule change is
    /// [`crate::RuleChange::ended_for`]. Calming Licid.
    ///
    /// [CR 116.2c]: https://yawgatog.com/resources/magic-rules/#R1162c
    MayPayToEnd(&'static crate::RuleChange),
    /// "Return [cards] to the battlefield face down under their owners' control" ([CR 708.3]):
    /// "Objects that are put onto the battlefield face down are turned face down before they enter
    /// the battlefield". Each is a 2/2 creature that was neither manifested nor cloaked, so it has
    /// no ward and can't be turned face up for its mana cost. The outcome is the permanents
    /// returned. Yarus, Roar of the Old Gods.
    ///
    /// [CR 708.3]: https://yawgatog.com/resources/magic-rules/#R7083
    ReturnFaceDown(Objects),
    /// "Return [cards] to the battlefield face down under [player's] control":
    /// [`KeywordEffect::ReturnFaceDown`], under the control of the one player named and not of
    /// their owners. Ashcloud Phoenix.
    ReturnFaceDownUnder(Objects, Players),
    /// "Return [cards] to the battlefield under [player's] control face down and tapped. It's a
    /// 2/2 [subtype] artifact creature", as on Missy. They enter tapped, with the face the way
    /// names, which lists their characteristics (CR 708.2a). Only a way whose cards enter
    /// together, neither manifested nor cloaked, is well-formed.
    ReturnFaceDownTappedAs(Objects, Players, super::FaceDownWay),
    /// "Note the name of [card] and put it onto the battlefield face down", under your control, with
    /// the face `way` names. The permanent remembers the name for its ability with
    /// [`KeywordEffect::MayCastCopyWithNotedName`] (see CR 607.2d). Magar of the Magic Strings.
    PutFaceDownWithNotedName { objects: Objects, way: FaceDownWay },
    /// "You may create a copy of the card with the noted name. You may cast the copy without paying
    /// its mana cost." A permanent with no noted name, such as a copy, does nothing.
    MayCastCopyWithNotedName,
    /// "Return [cards] to the battlefield face down under their owners' control. They're [subtype]
    /// lands" ([CR 708.2a], [CR 708.3]): each enters face down with only the land card type and
    /// `subtype` as its sole subtype, no name, no colors, no mana cost and no other abilities
    /// beyond the basic land type's intrinsic mana ability (CR 305.6). Not manifested, so it can't
    /// be turned face up for its mana cost. Yedora, Grave Gardener.
    ///
    /// [CR 708.2a]: https://yawgatog.com/resources/magic-rules/#R7082a
    /// [CR 708.3]: https://yawgatog.com/resources/magic-rules/#R7083
    ReturnFaceDownLand { cards: Objects, subtype: Subtype },
    /// "Turn [permanents] face down. They're [what the way lists]": [`Effect::TurnFaceDown`] with
    /// the characteristics of [`FaceDownWay::face`] in place of a plain 2/2's ([CR 708.2a]): "If a
    /// face-up permanent is turned face down by a spell or ability that doesn't list any
    /// characteristics for that object, it becomes a 2/2 face-down creature with no text, no name,
    /// no subtypes, and no mana cost." The way is one that is no keyword action
    /// ([`FaceDownWay::enter_together`]). Cyber Conversion.
    ///
    /// [CR 708.2a]: https://yawgatog.com/resources/magic-rules/#R7082a
    TurnFaceDownAs(Objects, FaceDownWay),
    /// Cumulative upkeep whose cost is an action ([CR 702.24a]).
    ///
    /// [CR 702.24a]: https://yawgatog.com/resources/magic-rules/#R70224a
    CumulativeUpkeepAction(&'static UpkeepAction),
    /// "[Objects] connives [count]" ([CR 701.50a], [CR 701.50e]): for each permanent, its
    /// controller draws `count` cards, then discards `count` cards, then puts a +1/+1 counter
    /// on it for each nonland card discarded this way. A permanent that has left the
    /// battlefield still connives, through its last-known information, and gets no counter.
    /// Ledger Shredder, Raffine's Informant, Body Launderer.
    ///
    /// [CR 701.50a]: https://yawgatog.com/resources/magic-rules/#R70150a
    /// [CR 701.50e]: https://yawgatog.com/resources/magic-rules/#R70150e
    Connive { objects: Objects, count: Amount },
    /// "[Player] recruits" ([CR 701.70a]): the player draws a card, then discards a card, and
    /// creates `token`, a 1/1 white Human Soldier, if the card discarded was a nonland card. A
    /// player who discards nothing creates nothing. Patient Instructor, The Queen of Dale.
    ///
    /// [CR 701.70a]: https://yawgatog.com/resources/magic-rules/#R70170a
    Recruit {
        player: Players,
        token: &'static CardDef,
    },
    /// "Remove all but [keep] [kind] counters from this source" ([CR 122.1]): the source's
    /// controller removes every `kind` counter on it beyond `keep`, and none if it has `keep` or
    /// fewer. A later "that many" ([`Amount::ThatMany`]) counts the counters actually removed, so
    /// a source with fewer than `keep` gives 0. Lily Bowen, Raging Grandma.
    ///
    /// [CR 122.1]: https://yawgatog.com/resources/magic-rules/#R1221
    RemoveAllBut { kind: CounterKind, keep: u8 },
    /// "[Player] learns" ([CR 701.48a]): the player may discard a card to draw a card, or may
    /// reveal a Lesson card they own from outside the game and put it into their hand, or do
    /// neither. Eyetwitch, Retriever Phoenix, Sparring Regimen.
    ///
    /// [CR 701.48a]: https://yawgatog.com/resources/magic-rules/#R70148a
    Learn(Players),
    /// "Clash with [an opponent]" ([CR 701.30a]): the ability's controller and the opponent
    /// each reveal the top card of their library and put it on the top or the bottom, and the
    /// controller wins if their card had the greater mana value, which
    /// [`crate::Condition::WonClash`] reads later in the same resolution. With more than one
    /// opponent, the controller chooses one. [`Objects::Those`] after it are still what the
    /// instruction before it acted on. Whirlpool Whelm, Broken Ambitions, Captivating Glance.
    ///
    /// [CR 701.30a]: https://yawgatog.com/resources/magic-rules/#R70130a
    Clash { opponent: Players },
    /// Fabricate's instruction ([CR 702.123a]): "you may put N +1/+1 counters on it. If you
    /// don’t, create N 1/1 colorless Servo artifact creature tokens", with `count` N and
    /// `token` the Servo. The
    /// controller chooses as it resolves; a creature no longer on the battlefield gets the
    /// tokens. Marionette Apprentice, Glint-Sleeve Artisan and Angel of Invention.
    ///
    /// [CR 702.123a]: https://yawgatog.com/resources/magic-rules/#R702123a
    Fabricate {
        count: u8,
        token: &'static crate::CardDef,
    },
    /// "[Objects] endures [count]" ([CR 701.63a]): "that permanent’s controller creates an N/N
    /// white Spirit creature token unless they put N +1/+1 counters on that permanent." `token`
    /// is the Spirit, whose power and toughness are the N it was created with
    /// ([`crate::Ability::sized_by_x`]). The permanent's controller chooses, who need not be the
    /// ability's; the last controller of one that has left the battlefield creates the token
    /// unasked. Enduring 0 does nothing ([CR 701.63b]). Fortress Kin-Guard, Krumar Initiate,
    /// Warden of the Grove.
    ///
    /// [CR 701.63a]: https://yawgatog.com/resources/magic-rules/#R70163a
    /// [CR 701.63b]: https://yawgatog.com/resources/magic-rules/#R70163b
    Endure {
        objects: Objects,
        count: Amount,
        token: &'static CardDef,
    },
    /// "[This creature] exploits" ([CR 702.110a]): its controller may sacrifice a creature, and
    /// if they do, the creature "exploits" the one sacrificed ([CR 702.110b]), which makes its
    /// [`crate::TriggerEvent::Exploits`] abilities trigger. Sidisi, Undead Vizier and Silumgar
    /// Butcher.
    ///
    /// [CR 702.110a]: https://yawgatog.com/resources/magic-rules/#R702110a
    /// [CR 702.110b]: https://yawgatog.com/resources/magic-rules/#R702110b
    Exploit,
    /// "[Player] populates" (CR 701.36a): the player chooses a creature token they control as
    /// the instruction resolves, which is no target, and creates a token that is a copy of
    /// it. A player who controls no creature token creates nothing (CR 701.36b). Rootborn
    /// Defenses, Vitu-Ghazi Guildmage, Sundering Growth.
    Populate { player: Players },
    /// "[Player] incubates [count]" (CR 701.53a): the player creates `token`, the predefined
    /// double-faced Incubator token, which enters with `count` +1/+1 counters on it. A count
    /// of 0 still creates the token. Sunfall, Blighted Burgeoning, Assimilate Essence.
    Incubate {
        player: Players,
        count: Amount,
        token: &'static CardDef,
    },
    /// "[Player] investigates[ twice]" ([CR 701.16a]): "“Investigate” means “Create a Clue
    /// token.”" The player creates `token`, the predefined Clue, `count` times, one after another.
    /// It is apart from [`Effect::CreateTokens`] because some Oracle texts say "create a Clue
    /// token" (Callous Inspector) and others "investigate": Tamiyo, Inquisitive Student,
    /// Thraben Inspector, Confront the Unknown.
    ///
    /// [CR 701.16a]: https://yawgatog.com/resources/magic-rules/#R70116a
    Investigate {
        player: Players,
        count: u8,
        token: &'static CardDef,
    },
    /// "Investigate X times, where X is ...", "investigate for each opponent who lost life
    /// this turn": [`KeywordEffect::Investigate`] a number of times that the game settles,
    /// read once before the first Clue
    /// ([CR 608.2h](https://yawgatog.com/resources/magic-rules/#R6082h)): "the answer is
    /// determined only once, when the effect is applied". Each investigate is separate
    /// ([CR 701.16a](https://yawgatog.com/resources/magic-rules/#R70116a)). Officious
    /// Interrogation, Teysa, Opulent Oligarch.
    InvestigateTimes {
        player: Players,
        times: &'static Amount,
        token: &'static CardDef,
    },
    /// "[Player] creates a [token] attached to [object]": the token, an Aura, enters
    /// attached to the object without targeting it (see CR 303.4f). If the object is gone or
    /// the Aura could not legally enchant it, the token is not created (see CR 303.4i). Role
    /// tokens are made so: Monstrous Rage, Charmed Clothier, Cursed Courtier.
    ///
    /// When `to` names several objects, it says "for each [object], [player] creates a [token]
    /// attached to it", all in one event (see CR 608.2f): Asinine Antics, Become Brutes.
    CreateAttached {
        player: Players,
        token: &'static CardDef,
        to: Objects,
    },
    /// Echo's instruction ([CR 702.30a]): "sacrifice it unless you pay [cost]", where the
    /// cost is the ability's own ([`crate::Ability::echo`]), read as it resolves, as
    /// cumulative upkeep reads its own. Only a controller who can pay is asked (see CR 118.3).
    /// Avalanche Riders, Deranged Hermit, Karmic Guide.
    ///
    /// [CR 702.30a]: https://yawgatog.com/resources/magic-rules/#R70230a
    Echo,
    /// Recover's instruction ([CR 702.59a]): "you may pay [cost]. If you do, return this card
    /// from your graveyard to your hand. Otherwise, exile this card", with the ability's own cost
    /// ([`crate::Ability::recover`]). A card no longer there is not asked about. Krovikan Rot.
    ///
    /// [CR 702.59a]: https://yawgatog.com/resources/magic-rules/#R70259a
    Recover,
    /// "[Permanents] become renowned" ([CR 702.112b]): "Renowned is a designation that has no
    /// rules meaning other than to act as a marker that the renown ability and other spells and
    /// abilities can identify. Only permanents can be or become renowned." An object that is
    /// not on the battlefield is not affected, and a renowned permanent stays so until it
    /// leaves. Renown's instruction ([`crate::Ability::renown`]): Topan Freeblade, Consul's
    /// Lieutenant, Rhox Maulers.
    ///
    /// [CR 702.112b]: https://yawgatog.com/resources/magic-rules/#R702112b
    BecomeRenowned(Objects),
    /// "Pair this creature with [creature]" (soulbond, [CR 702.95a]): the creature the
    /// ability is on and one of `with` become paired, while both are still unpaired creatures
    /// on the battlefield under the ability controller's control ([CR 702.95c]). With
    /// [`Objects::TriggeredOn`] the controller is asked whether to pair with that creature;
    /// with a set, which one of it, if any. Wolfir Silverheart, Deadeye Navigator, Druid's
    /// Familiar and Silverblade Paladin ([`crate::Ability::soulbond`]).
    ///
    /// [CR 702.95a]: https://yawgatog.com/resources/magic-rules/#R70295a
    /// [CR 702.95c]: https://yawgatog.com/resources/magic-rules/#R70295c
    Pair { with: Objects },
    /// "Sacrifice this permanent unless you exile another [filter] you control" (champion, see
    /// CR 702.72a), which links the card to it. The choice is no target ([`crate::Ability::champion`]).
    Champion { filter: &'static Filter },
    /// "[Player] blights [count]" ([CR 701.68a]): "To “blight N” means to put N -1/-1 counters
    /// on a creature you control." The player chooses one creature they control as the
    /// instruction resolves, which is no target, and puts every counter on it; it need not
    /// survive them. A player who controls no creature puts none. Blight as a cost is
    /// [`crate::CostPart::blight`]. Dream Seizer and Boggart Mischief use this effect in
    /// their enters abilities.
    ///
    /// [CR 701.68a]: https://yawgatog.com/resources/magic-rules/#R70168a
    Blight { player: Players, count: Amount },
    /// "[Permanents] become saddled until end of turn" ([CR 702.171b]): "Saddled is a
    /// designation that has no rules meaning other than to act as a marker that spells and
    /// abilities can identify. Only permanents can be or become saddled. Once a permanent has
    /// become saddled, it stays saddled until the end of the turn or it leaves the battlefield.
    /// Being saddled is not a part of the permanent's copiable values." Saddle's effect
    /// ([`crate::Ability::saddle`]): Caustic Bronco, Guardian Sunmare, District Mascot.
    ///
    /// [CR 702.171b]: https://yawgatog.com/resources/magic-rules/#R702171b
    BecomeSaddled(Objects),
    /// "Suspect [creatures]" ([CR 701.60a]): "That creature becomes suspected until it leaves the
    /// battlefield or until a spell or ability causes it to no longer be suspected." A suspected
    /// creature has [`crate::SUSPECTED_KEYWORDS`], and one that is suspected already is not affected
    /// ([CR 701.60d]). J. Jonah Jameson.
    ///
    /// [CR 701.60a]: https://yawgatog.com/resources/magic-rules/#R70160a
    /// [CR 701.60d]: https://yawgatog.com/resources/magic-rules/#R70160d
    Suspect(Objects),
    /// "[Creatures] are no longer suspected" ([CR 701.60a]): "That creature becomes suspected until
    /// it leaves the battlefield or until a spell or ability causes it to no longer be suspected."
    /// It loses what being suspected gave it, and keeps menace or "can’t block" from anything else.
    /// One that isn't suspected is not affected. "If you do" after it asks whether any creature
    /// stopped being suspected. Absolving Lammasu, Eliminate the Impossible.
    ///
    /// [CR 701.60a]: https://yawgatog.com/resources/magic-rules/#R70160a
    Unsuspect(Objects),
    /// "[Creatures] are no longer goaded": it ends each goad that [`Effect::Goad`] started on
    /// them, whichever players goaded them ([CR 701.15a]): "Until the next turn of the controller
    /// of that spell or ability, that creature is goaded." An effect that says itself for how long
    /// a creature is goaded, and a static ability that says it is, go on, so a creature they are
    /// about is still goaded. One that isn't goaded is not affected. Serene Sleuth.
    ///
    /// [CR 701.15a]: https://yawgatog.com/resources/magic-rules/#R70115a
    Ungoad(Objects),
    /// "Goad all creatures with a name chosen for this" ([CR 701.15a]): each creature on the
    /// battlefield, whoever controls it, that has any of the card names chosen for the source, those
    /// that [`Effect::LinkChosen`] kept for it and the one this resolution chose. A source that has
    /// left is read as it was. Day of the Moon.
    ///
    /// [CR 701.15a]: https://yawgatog.com/resources/magic-rules/#R70115a
    GoadNamedHere,
    /// "Remove [objects] from combat" ([CR 506.4]): "A creature that’s removed from combat stops
    /// being an attacking, blocking, blocked, and/or unblocked creature." It deals no combat
    /// damage from then on, and what blocked it stays blocking. It stays tapped or untapped
    /// ([CR 506.4b]). Reconnaissance.
    ///
    /// [CR 506.4]: https://yawgatog.com/resources/magic-rules/#R5064
    /// [CR 506.4b]: https://yawgatog.com/resources/magic-rules/#R5064b
    RemoveFromCombat(Objects),
    /// "Remove [a blocking creature] from combat, and creatures it was blocking that had become
    /// blocked by only that creature this combat become unblocked." A removed blocker would
    /// otherwise leave them blocked ([CR 509.1h]): "A creature remains blocked even if all the
    /// creatures blocking it are removed from combat." One that isn't blocking is only removed.
    /// Imprison.
    ///
    /// [CR 509.1h]: https://yawgatog.com/resources/magic-rules/#R5091h
    RemoveFromCombatUnblocking(Objects),
    /// "If each of those creatures could block all creatures that the other is blocking, remove both
    /// of them from combat. Each one then blocks all creatures the other was blocking." Of exactly
    /// two blocking creatures; of any other number nothing happens. Being tapped, evasion,
    /// protection and the number of creatures one may block count, and costs to block don't. The
    /// attackers stay blocked, and the two block anew: abilities that trigger as they block, or as
    /// a creature blocks an attacker, trigger again (see [CR 509.3a], see [CR 509.3d]), and those of
    /// "becomes blocked" don't (see [CR 509.3c]). One whose counterpart's attackers have all left
    /// combat blocks nothing and is only removed. Sorrow's Path.
    ///
    /// [CR 509.3a]: https://yawgatog.com/resources/magic-rules/#R5093a
    /// [CR 509.3c]: https://yawgatog.com/resources/magic-rules/#R5093c
    /// [CR 509.3d]: https://yawgatog.com/resources/magic-rules/#R5093d
    SwapWhatTheyBlock(Objects),
    /// Remove a blocking creature from combat, unblocking attackers no other creature blocked
    /// this combat, then have it block an attacking creature of your choice (see CR 509.1h, 509.3c).
    MoveBlocker { blocker: Objects },
    /// "Remove [a creature] from combat. Creatures it was blocking that had become blocked by only
    /// that creature this combat become unblocked. You may have it block an attacking creature of
    /// your choice." [`KeywordEffect::MoveBlocker`] with the new block optional. False Orders.
    MayMoveBlocker { blocker: Objects },
    /// "Choose a player or planeswalker [with] is attacking. [Objects] is attacking that player or
    /// planeswalker": it never attacked, so nothing triggers on it (see CR 508.4). Tahngarth.
    BecomeAttacking { objects: Objects, with: Players },
    /// Of two blocked attacking creatures: "If each of those creatures could be blocked by all
    /// creatures that the other is blocked by, each creature that's blocking exactly one of those
    /// attacking creatures stops blocking it and is blocking the other attacking creature." The
    /// restrictions that a declaration checks ([CR 509.1b]) say what could be blocked, and if any
    /// of them forbids one of the new blocks nothing moves. Both creatures stay blocked, even one
    /// that nothing blocks any more ([CR 509.1h]), and nothing "blocks" or "becomes blocked" again.
    /// Without two such creatures, as when a target has become illegal, it does nothing. General
    /// Jarkeld.
    ///
    /// [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
    /// [CR 509.1h]: https://yawgatog.com/resources/magic-rules/#R5091h
    ExchangeBlockers(Objects),
    /// "End the combat phase" ([CR 725.2]): exile every spell and ability on the stack, this one
    /// too, remove all creatures from combat and go straight to the next phase, so nothing after
    /// it happens and no "at end of combat" ability triggers. Outside a combat phase it does
    /// nothing ([CR 725.2g]). Merciful Mandate.
    ///
    /// [CR 725.2]: https://yawgatog.com/resources/magic-rules/#R7252
    /// [CR 725.2g]: https://yawgatog.com/resources/magic-rules/#R7252g
    EndCombatPhase,
    /// "Reselect which player or permanent [attackers] is attacking", one by one (see CR 508.7),
    /// or "you may reselect" if `optional`. Tuvok, Chief Tactical Officer.
    ReselectAttackTarget { attackers: Objects, optional: bool },
    /// "You may reselect which player [attackers] is attacking": among its controller's
    /// opponents, never a planeswalker or a battle (see CR 508.7). Capricopian.
    ReselectAttackedPlayer(Objects),
    /// "[attackers] are now attacking [player]", with no choice and no new declaration (see CR
    /// 508.7). One whose controller can't attack that player keeps what it attacks. Portal
    /// Manipulator.
    MoveAttackers { attackers: Objects, player: Players },
    /// "If you gain control of a creature this way, tap it, and it's attacking that player": the
    /// instruction after the one that has the ability's controller gain control of `creatures`. One
    /// they don't control now is not affected. One they do is tapped, and attacks `player`
    /// themselves, never a planeswalker of theirs ([CR 508.4]): "if an effect states that a creature
    /// is attacking, its controller chooses which defending player ... it's attacking (unless the
    /// effect has already specified). Such creatures are “attacking” but, for the purposes of
    /// trigger events and effects, they never “attacked.”" Defender, summoning sickness and costs
    /// to attack don't matter ([CR 508.4c]). `player` controlled the creatures until
    /// then, so when that is the ability's controller, as of a copy, nothing is gained or tapped. The
    /// outcome is the creatures gained. Midnight Crusader Shuttle.
    ///
    /// [CR 508.4]: https://yawgatog.com/resources/magic-rules/#R5084
    /// [CR 508.4c]: https://yawgatog.com/resources/magic-rules/#R5084c
    AttackAfterControl { creatures: Objects, player: Players },
    /// Repeat the indexed delayed trigger for this object this turn. As with
    /// [`Effect::Delay`], the trigger carries the object. Each hit supplies its own amount.
    RepeatDamageWatch(Objects, u8),
    /// "For each [kind] counter you put on a creature this way, [at the beginning of the next end
    /// step, ...] that creature", right after counters are distributed among targets
    /// ([`super::build::distribute_counters`]): the delayed ability of this index, once for each
    /// permanent that got any, carrying it and how many it got ([`crate::Amount::Carried`]), as
    /// [`Effect::Delay`] does. A permanent that got none is given no ability. Shambling Swarm.
    DelayForCountersPut(u8),
    /// "Harness [this permanent]" ([CR 701.64a]): "If this permanent isn’t harnessed, it becomes
    /// harnessed." It then has its ∞ abilities ([`crate::Ability::infinity`]). The Soul Stone.
    ///
    /// [CR 701.64a]: https://yawgatog.com/resources/magic-rules/#R70164a
    Harness,
    /// "If [objects] don't have suspend, they gain suspend", of cards in exile ([CR 702.62a]):
    /// each card without suspend has, for as long as it stays in exile, the two triggered
    /// abilities of suspend that work there ([`crate::SUSPEND_UPKEEP`], [`crate::SUSPEND_CAST`]).
    /// A card that has suspend keeps its own. The special action of suspend, which works in a
    /// hand, does nothing for a card in exile. An object that is in another zone gains nothing.
    /// Taigam, Master Opportunist.
    ///
    /// [CR 702.62a]: https://yawgatog.com/resources/magic-rules/#R70262a
    GainSuspend(Objects),
    /// "[Cards] gain [the face's granted ability]", of cards in exile: each has the triggered or activated
    /// ability, one of the face's [`crate::Face::grants`], for as long as it stays in exile
    /// ([CR 113.6b]): "An ability that states which zones it functions in functions only from
    /// those zones." So "you" in it is the card's owner. A card gains two abilities by two of
    /// these. An object in another zone, a copy and a token gain nothing. Uvilda, Dean of
    /// Perfection.
    ///
    /// [CR 113.6b]: https://yawgatog.com/resources/magic-rules/#R1136b
    GainInExile(super::CardGrant),
    /// "[Spells] gain [ability]" (see [CR 400.7a]): gives each named spell on the stack one of
    /// the face's [`crate::Face::grants`], a static replacement ability that modifies how the
    /// permanent the spell becomes enters the battlefield, such as bloodthirst or sunburst. It ends if the
    /// spell leaves the stack without entering, and a copy of the spell does not copy the effect
    /// (see CR 707.2). Bloodlord of Vaasgoth.
    ///
    /// [CR 400.7a]: https://yawgatog.com/resources/magic-rules/#R4007a
    GrantSpellAbility(super::CardGrant),
    /// Links `cards` in exile to each of the permanents `to`, so that an ability of the permanent
    /// finds them as "the exiled card" ([`Objects::ExiledWithThis`]). The Oracle text doesn't say
    /// it: a token created with "When this token leaves the battlefield, return the exiled card"
    /// refers to the card exiled as it was created ([CR 607.2a]): "The second ability refers only
    /// to cards in the exile zone that were put there as a result of an instruction to exile them
    /// in the first ability." Each of several tokens is linked. A copy of such a token has the
    /// ability and is linked to nothing. An
    /// ability that the token copied names what the token itself exiled, never these cards. The
    /// outcome stays that of the instruction before. Hofri Ghostforge.
    ///
    /// [CR 607.2a]: https://yawgatog.com/resources/magic-rules/#R6072a
    LinkExiled { cards: Objects, to: Objects },
    /// "Exile [card] and the top [count] cards of your library in a face-down pile. If you do,
    /// shuffle that pile and put it back on top of your library." `card` is a card in your
    /// graveyard. With it gone from there, nothing is exiled. A shorter library gives all it
    /// has (see CR 609.3).
    ShuffleIntoTop { card: Objects, count: crate::Amount },
    /// "`opponent` reveals the top `look` cards of their library, may put a `filter` card from
    /// among them onto the battlefield, then puts the rest into their graveyard. You do the same
    /// with the top `look` cards of your library. If two creatures are put onto the battlefield
    /// this way, those creatures fight each other" ([CR 701.14a]). Guild Feud.
    ///
    /// [CR 701.14a]: https://yawgatog.com/resources/magic-rules/#R70114a
    DigBothAndFight {
        opponent: Players,
        look: u8,
        filter: Filter,
    },
    /// "Move all counters from [from] onto [to]", one permanent each (see CR 122.5). Fate Transfer.
    MoveAllCounters { from: Objects, to: Objects },
    /// "Move all [kind] counters from [from] onto [to]", one permanent each (see CR 122.5).
    /// Black Panther, Wakandan King.
    MoveAllCountersOfKind {
        from: Objects,
        to: Objects,
        kind: CounterKind,
    },
    /// "Move [count] [kind] counters from [from] onto [to]", one permanent each, or as many as
    /// [from] has where it has fewer (see CR 122.5, CR 609.3). Tester of the Tangential moves
    /// the X it paid ([`super::build::move_paid_counters`]).
    MoveCounters {
        from: Objects,
        to: Objects,
        kind: CounterKind,
        count: super::Amount,
    },
    /// "The next spell [player] casts this turn can't be countered": a mark on the player until
    /// end of turn, which the next spell they cast takes with it as it becomes cast
    /// ([CR 601.2i]), so that the spell is under [`crate::CANT_BE_COUNTERED`]. A copy of a spell
    /// is not cast, so it takes no mark. Mistrise Village.
    ///
    /// [CR 601.2i]: https://yawgatog.com/resources/magic-rules/#R6012i
    NextSpellCantBeCountered(Players),
    /// "[Spell] can't be countered": puts each spell among the objects under
    /// [`crate::CANT_BE_COUNTERED`] until it leaves the stack. Vexing Shusher.
    CantBeCountered(Objects),
    /// "The next spell [player] casts this turn has improvise" (or delve, or convoke): until end
    /// of turn or until they cast a spell, the player is under the rule change of
    /// [`crate::NEXT_SPELL_HAS`] for the keyword, so that it applies while that spell is paid
    /// for. It ends as the spell becomes cast, whether or not the spell used it
    /// ([CR 611.2f]): such effects "begin to apply at the time that player next puts an
    /// appropriate spell on the stack". A copy of a spell is not cast. The keywords are one of
    /// those three alone. Archway of Innovation.
    ///
    /// [CR 611.2f]: https://yawgatog.com/resources/magic-rules/#R6112f
    NextSpellHas(Players, Keywords),
    /// "The next spell [player] casts this turn costs {N} less to cast": until end of turn or until
    /// they cast a spell, the player is under the rule change of
    /// [`crate::NEXT_SPELL_COSTS_LESS`] for N, so that it is among the reductions of that spell's
    /// total cost ([CR 601.2f]). It ends as the spell becomes cast, whether or not the spell had
    /// generic mana to reduce. Two such effects both reduce the same spell. A copy of a spell is
    /// not cast. Peerless Samurai.
    ///
    /// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
    NextSpellCostsLess(Players, u8),
    /// "The next [kind of] spell [player] casts this turn can be cast as though it had flash", and
    /// what else is said of that spell ([`super::NextSpellFlash`]). Quicken, Savage Summoning.
    NextSpellMayFlash(super::NextSpellFlash),
    /// "The next [kind of] spell [player] casts this turn can be cast without paying its mana cost"
    /// ([CR 118.9]), of a [`crate::RuleChange::cast_without_paying`] for "you" from any zone, which
    /// says the kind of spell ([`super::free_spells`]). Until end of turn, or until that spell
    /// becomes cast, the player is under the rule change. The spell ends it even if its mana cost
    /// was paid ([CR 611.2f]), and one of another kind leaves it. World War Hulk. The rule change may
    /// name spells "of the chosen type", a card type its source chose as it entered
    /// ([`super::names_chosen_card_type`]): Apex Observatory.
    ///
    /// [CR 118.9]: https://yawgatog.com/resources/magic-rules/#R1189
    /// [CR 611.2f]: https://yawgatog.com/resources/magic-rules/#R6112f
    NextSpellFree(Players, &'static crate::RuleChange),
    /// Give the next matching spell this turn one instance of storm as it is cast ([`super::storm_spells`]).
    NextSpellHasStorm(Players, &'static crate::RuleChange),
    /// Reduce the next spell's generic cost this turn by the resolved amount.
    NextSpellReduction(Amount),
    /// Offer life equal to mana value instead of the next spell's mana cost this turn.
    NextSpellLifeCost,
    /// Give the next matching spell cascade this turn.
    NextSpellCascade(Filter),
    /// Give the next spell that player casts this turn cascade.
    NextCascadeFor(Players),
    /// The planar controller may planeswalk in Planechase (CR 701.31a).
    MayPlaneswalk(Players),
    /// Dispatch chaos for applicable planes (CR 311.7).
    ChaosEnsues,
    /// "The next time [player] casts [a spell] from [zone] this turn, put that card into [their]
    /// hand instead of into [their] graveyard as it resolves" (see CR 614.1a). It waits for a
    /// spell that `spells` accepts, cast from `from`, and every one that waits for that spell ends
    /// with its cast. A copy of a spell is not cast. Soulfire Grand Master.
    NextResolveToHand {
        player: Players,
        spells: Filter,
        from: Zone,
    },
    /// "Behold a [quality]" ([CR 701.4a]): "Reveal a [quality] card from your hand or choose a
    /// [quality] permanent you control on the battlefield." The controller picks one object that
    /// `filter` accepts from both together, which is no target, and nothing else happens to it.
    /// So [`crate::Objects::Those`] after it still names what the instruction before it acted on,
    /// as Elven Passage's "you may behold an Elf. If you do, untap that land" means, and
    /// [`crate::Condition::Did`] is "if you do". Under [`Effect::May`] nothing is asked
    /// while there is nothing to behold. Beholding as a cost is [`crate::CostPart::behold`].
    /// Sarkhan, Dragon Ascendant.
    ///
    /// [CR 701.4a]: https://yawgatog.com/resources/magic-rules/#R7014a
    Behold { filter: &'static Filter },
    /// "[Player] may collect evidence X" ([CR 701.59a]): the player says whether to, then
    /// chooses X ([CR 107.3f]), from 0 to the total mana value of their graveyard, and exiles
    /// cards of at least that much. The count of the outcome is X, which "when you do" carries,
    /// and it was done even for 0. Incinerator of the Guilty.
    ///
    /// [CR 107.3f]: https://yawgatog.com/resources/magic-rules/#R1073f
    /// [CR 701.59a]: https://yawgatog.com/resources/magic-rules/#R70159a
    CollectEvidenceX(Players),
    /// "You may exile [card] and collect evidence N": the controller does both or neither,
    /// and only while the card is still in the graveyard and the other cards of their own
    /// graveyard reach N ([CR 701.59b]). The exiled card is what the instruction acted on,
    /// which "if you do, return it" names. Lamplight Phoenix.
    ///
    /// [CR 701.59b]: https://yawgatog.com/resources/magic-rules/#R70159b
    ExileAndCollectEvidence { card: Objects, n: u8 },
    /// "[Player] takes an extra turn after this one. During that turn, [rule change]"
    /// ([CR 500.7]): [`Effect::ExtraTurn`] with a rule changed for that turn alone. Alchemist's
    /// Gambit.
    ///
    /// [CR 500.7]: https://yawgatog.com/resources/magic-rules/#R5007
    ExtraTurn(super::ExtraTurn),
    /// What happens the next time a player or a permanent would do something ([`NextTime`]).
    NextTime(NextTime),
    /// "You may put a [quality] card you own from outside the game" into your hand or on top of your
    /// library, as `to` says ([CR 400.11b]): "Some effects bring cards into a game from outside the
    /// game." It is [`Effect::Wish`] for a card that is not revealed, since nothing says so. The
    /// outcome is the card. The Raven's Warning, Death Wish.
    ///
    /// [CR 400.11b]: https://yawgatog.com/resources/magic-rules/#R40011b
    WishUnrevealed { filter: Filter, to: Zone },
    /// "Choose [min], ..., or [max] at random": each number is as likely as another, and no player
    /// decides. The count of the outcome is the number, which the next instruction reads as
    /// [`Amount::ThatMany`]. A permanent's own as it enters is
    /// [`crate::Rewrite::ChooseRandomNumber`]. Tibalt's Trickery.
    ChooseRandomNumber { min: u8, max: u8 },
    /// "[+N]" or "[−N]" inside an effect rather than a loyalty cost: puts or removes that many
    /// loyalty counters on the resolving source (see CR 606.4, CR 609.3). Negative changes
    /// remove as many counters as the permanent has and count as done only on full removal.
    /// Comet, Stellar Pup.
    ChangeLoyalty(i8),
    /// An instruction about the ante zone ([`AnteEffect`]).
    Ante(&'static AnteEffect),
    /// An instruction each of some players carries out ([`super::PlayersEffect`]).
    Players(super::PlayersEffect),
    /// "Destroy [objects]. [This] deals damage to [player] equal to their total power": destroy
    /// the set, then deal damage to the player equal to the set's total power. One that left
    /// counts with the power it last had, and one that stayed, as an indestructible one does, with
    /// its power now (CR 608.2h). Powers below zero lower the total. Angrath, Minotaur Pirate.
    DestroyThenDamageByPower { objects: Objects, player: Players },
    /// Cipher as its spell resolves ([CR 702.99a]): "If this spell is represented by a card, you may
    /// exile this card encoded on a creature you control". The creature then has the ability of
    /// [`crate::designations::CIPHER`] for as long as the card stays encoded on it. It is the last
    /// instruction of its spell. The outcome is the card, if it was exiled. Hidden Strings.
    ///
    /// [CR 702.99a]: https://yawgatog.com/resources/magic-rules/#R70299a
    Cipher,
    /// Myriad's instruction ([CR 702.116a]): "for each opponent other than defending player, you
    /// may create a token that’s a copy of this creature that’s tapped and attacking that player
    /// or a planeswalker they control. If one or more tokens are created this way, exile the
    /// tokens at end of combat." The outcome is the tokens. Muddle, the Ever-Changing.
    ///
    /// [CR 702.116a]: https://yawgatog.com/resources/magic-rules/#R702116a
    Myriad,
    /// Create a token for each creature and fight each pair (see CR 701.14).
    FightPairedTokens {
        token: &'static CardDef,
        against: Objects,
    },
    /// Mobilize's attack trigger instruction ([CR 702.181a]) when granted by another permanent
    /// (such as Infantry Shield) whose delayed end-step sacrifice is
    /// [`crate::MOBILIZE_SACRIFICE`]. Reads `count` on resolution using last known values if the
    /// creature has left the battlefield.
    ///
    /// [CR 702.181a]: https://yawgatog.com/resources/magic-rules/#R702181a
    Mobilize {
        count: Amount,
        token: &'static CardDef,
    },
    /// Aura swap's instruction ([CR 702.65a]): "You may exchange this permanent with an Aura card
    /// in your hand." The Aura card enters attached to what this permanent was attached to as this
    /// permanent returns to its owner's hand. "If either half of the exchange can’t be completed,
    /// the ability has no effect" ([CR 702.65b]). The outcome is the Aura that entered. Arcanum
    /// Wings.
    ///
    /// [CR 702.65a]: https://yawgatog.com/resources/magic-rules/#R70265a
    /// [CR 702.65b]: https://yawgatog.com/resources/magic-rules/#R70265b
    AuraSwap,
    /// Haunt ([CR 702.55a]): "exile it haunting target creature."
    ///
    /// [CR 702.55a]: https://yawgatog.com/resources/magic-rules/#R70255a
    Haunt,
    /// "Empower Jace [amount]" ([CR 701.71a]): the player creates a [`JACE_TOKEN`] if they control
    /// no Jace planeswalker token, then puts that many loyalty counters on one they control and
    /// choose. The outcome is the token chosen. Protege's Awakening.
    ///
    /// [CR 701.71a]: https://yawgatog.com/resources/magic-rules/#R70171a
    EmpowerJace(Amount),
    /// "Note the type of mana spent to pay this activation cost": the permanent whose activated
    /// ability this is remembers it ([CR 106.1b]) in place of what it noted before, for
    /// [`crate::mana::Kinds::LastNoted`]. A cost raised to more than one mana may note several types,
    /// and one for which no mana was spent changes no note. A copy of the ability was not paid for,
    /// so it notes nothing. Jeweled Amulet.
    ///
    /// [CR 106.1b]: https://yawgatog.com/resources/magic-rules/#R1061b
    NoteManaSpent,
    /// "Note the type and amount of mana spent to pay this activation cost": the permanent whose
    /// activated ability this is remembers how much mana of each of the six types was spent
    /// ([CR 106.1b]), for [`crate::mana::Kinds::LastNotedOf`]. The note takes the place of the one
    /// before, also when no mana was spent. Only mana that was spent counts, and not the value of X, so
    /// a cost that something reduced notes less. A copy of the ability was not paid for, so it notes
    /// that no mana was spent. Ice Cauldron.
    ///
    /// [CR 106.1b]: https://yawgatog.com/resources/magic-rules/#R1061b
    NoteManaAmountSpent,
    /// "For each card [exiled this way], copy it, and you may cast the copy without paying its mana
    /// cost" ([CR 707.12]): copies each card in the set once and offers the controller a free cast
    /// of each copy in any order, with no shared mana value limit. Uncast copies cease to exist.
    /// Mizzix's Mastery.
    ///
    /// [CR 707.12]: https://yawgatog.com/resources/magic-rules/#R70712
    CopyEachAndOfferCast(Objects),
    /// "The sector of your choice" (see CR 702.158d): the controller chooses alpha, beta or gamma
    /// as this happens, even one with no creatures. The outcome is each creature in that sector,
    /// which the next instruction names as [`crate::effect::Objects::Those`].
    ChooseSector,
    /// "If damage from a creature source is prevented this way, [this] deals that much damage to that
    /// creature. If damage from a noncreature source is prevented this way, [this] deals that much
    /// damage to the source's controller": the body of the [`crate::Replacement::IF_PREVENTED`]
    /// ability that a [`crate::Prevention::AllFromAnySource`] shield on you and the permanents of a
    /// filter names. It is done once for each source whose damage the shield prevented at one time,
    /// for all of that source's damage. Comeuppance.
    ReflectPrevented,
    /// Exile `cards`; if a card is exiled this way, `host` gains the exiled combat-cast trigger.
    ExileAndGrantCombatCast { cards: Objects, host: Objects },
    /// Paradigm's final spell instruction (CR 702.192a).
    Paradigm,
    /// Store how many were sacrificed for this stack object: the permanents that the last
    /// instruction to sacrifice of this effect sacrificed, whoever controlled them. The spell whose
    /// "when you cast this spell" ability says it keeps the number while it is on the stack, for
    /// [`PaidAmount::SacrificedForSpell`]. A spell that has left the stack keeps none, and a copy of the
    /// spell has none of its own. Gluttonous Hellkite.
    RememberSacrificedOnSpell,
    /// Note this number for the source: the spell whose "when you cast this spell" ability says it
    /// keeps the number while it is on the stack, for [`Amount::NotedOnSpell`]. A second such
    /// ability of the same spell, as a copy of the first is, adds its number. A spell that has left
    /// the stack keeps none, and a copy of the spell has none of its own. Naya Soulbeast.
    NoteNumberOnSpell(&'static Amount),
    /// "Look at the top `n` cards of your library. As many times as you choose, you may pay
    /// `life` life, put those cards on the bottom of your library in any order, then look at the
    /// top `n` cards of your library. Then shuffle and put the last cards you looked at this way
    /// on top in any order." Lim-Dûl's Vault.
    LookAgainForLife { n: u8, life: u8 },
    /// "Convert [objects]" ([CR 701.28a]): "To convert a permanent, turn it so that its other face
    /// is up." It is done as [`Effect::Transform`] is, by the same rules, and whatever asks about
    /// a transform sees it too. "If you do" after it asks whether any permanent was turned.
    ///
    /// [CR 701.28a]: https://yawgatog.com/resources/magic-rules/#R70128a
    Convert(Objects),
    /// "Exile [that spell] instead of putting it into a graveyard as it resolves" ([CR 614.1a]),
    /// linked to the object whose ability it is, whose other abilities find the card among "the
    /// cards exiled with this" ([`Objects::ExiledWithThis`]). Whoever owns the spell, it replaces
    /// only where the spell goes as it resolves: one that is countered or has no legal target goes
    /// where it would, and a copy, which is no card, is linked to nothing. If several objects say
    /// it of one spell, its controller chooses which one exiles it ([CR 616.1]). It applies also
    /// once the source has left. The spell is the one its ability's trigger recorded. River Song's
    /// Diary. [`crate::StackEffect::ExileOnResolveWith`] exiles the spell with a counter and links
    /// it to nothing.
    ///
    /// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
    /// [CR 616.1]: https://yawgatog.com/resources/magic-rules/#R6161
    ExileOnResolve(Objects),
    /// "Return [cards] to the battlefield converted under their owners' control" ([CR 712.11a]):
    /// each "enters the battlefield with its back face up", as a new object, and a card that isn't
    /// double-faced stays where it is. It is done as [`super::build::return_transformed`] is. The
    /// outcome is the permanents that entered. Optimus Prime, Hero.
    ///
    /// [CR 712.11a]: https://yawgatog.com/resources/magic-rules/#R71211a
    ReturnConverted(Objects),
    /// "[That permanent] phases in" ([CR 702.26c]): "If a permanent phases in, its status changes to
    /// “phased in.” The game once again treats it as though it exists." The permanents are those the
    /// delayed ability carries ([`Objects::Carried`]), which this instruction alone finds while they
    /// are phased out, and what phased out attached to one of them comes with it. One that is phased
    /// in already is not affected, and neither is one that can't phase in now. The outcome is the
    /// permanents that phased in. The Pandorica.
    ///
    /// [CR 702.26c]: https://yawgatog.com/resources/magic-rules/#R70226c
    PhaseIn(Objects),
    /// "Only [objects] can attack during that combat phase" ([CR 508.1c]), of the combat phase that
    /// the [`Effect::AdditionalPhases`] just before it added. The creatures are those it names now,
    /// so one that leaves and returns is not among them, and no other creature can attack then
    /// ([`crate::ONLY_CHOSEN_ATTACK`]). Nothing happens if no combat was added. Last Night Together.
    ///
    /// [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
    CombatOnly(Objects),
    /// "Roll the planar die when playing Planechase". No supported format has a planar die, so
    /// it has no effect: no result, no choice and no trigger (see CR 901.3 and CR 609.3).
    /// Fractured Powerstone.
    RollPlanarDie,
    /// Deal damage to a creature, its excess to its controller instead (see CR 120.4a). It is done
    /// ([`crate::Condition::Did`]) if any was excess. Megatron, Destructive Force.
    ExcessToController { to: Objects, amount: Amount },
    /// "Choose [keyword] or [keyword] at random. [Objects] gains that ability until end of turn."
    /// Blitzwing, Adaptive Assailant.
    ModifyAtRandom(super::ByChoice),
}
