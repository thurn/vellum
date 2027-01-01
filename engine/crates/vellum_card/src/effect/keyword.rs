//! [`KeywordEffect`]: the instructions that a keyword ability, a keyword action or a
//! predefined token type defines, reached through [`Effect::Keyword`].
//!
//! Each walker of [`Effect`] has one arm for [`Effect::Keyword`], which calls a method here,
//! so that adding a variant touches this file, its rendering and its interpreter only.

mod asks;
mod combat;
mod created;
mod designation;
mod does;
pub(super) mod each_player;
mod face_down;
mod helpers;
mod jace;
mod malformed;
mod next_resolve;
mod next_spell;
mod operands;
mod placed;
mod started;
mod subject;
mod upkeep;

pub use combat::CombatEffect;
pub use designation::DesignationEffect;
pub use face_down::FaceDownEffect;
pub use helpers::CHOOSE_SECTOR;
pub use jace::{EMPOWER_JACE_MOST, JACE_TOKEN, empower_jace};
pub use next_spell::NextSpellEffect;
pub use upkeep::{UpkeepAction, UpkeepLimit};

use crate::CardDef;
use crate::characteristics::Keywords;
use crate::counter::CounterKind;
#[cfg(doc)]
use crate::effect::Effect;
use crate::effect::{Amount, AnteEffect, Arrival, NextTime, Objects, Players};
use crate::filter::Filter;
use crate::ids::Zone;

/// An instruction whose rules a keyword ability, a keyword action or a predefined token type
/// defines (CR 701, CR 702, CR 111.10): bolster, connive, learn, clash, fabricate, exploit,
/// populate, incubate, investigate, endure, creating a token attached to an object, pairing,
/// harnessing, gaining suspend and beholding. Four families of instructions have an enum of their
/// own: [`FaceDownEffect`], [`CombatEffect`], [`NextSpellEffect`] and [`DesignationEffect`].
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
    /// "[Player] populates" (CR 701.36a, 701.36b): they copy a creature token they control.
    Populate { player: Players },
    /// "Populate. The token enters tapped and attacking": it arrives as `arrival` says. Ghired.
    PopulateArriving {
        player: Players,
        arrival: &'static Arrival,
    },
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
    /// "Put one of those cards into that player's graveyard and the rest on top of their
    /// library in any order": puts [`Objects::Those`], the cards just chosen, into the
    /// graveyard, then you arrange the other cards of `among` on top of that library. They
    /// end up there even if a chosen card shuffled itself into it instead. Cruel Fate.
    BuryThoseRestOnTop { among: Objects },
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
    /// "[Spell] can't be countered": puts each spell among the objects under
    /// [`crate::CANT_BE_COUNTERED`] until it leaves the stack. Vexing Shusher.
    CantBeCountered(Objects),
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
    /// ([CR 500.7]): [`TurnEffect::ExtraTurn`] with a rule changed for that turn alone. Alchemist's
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
    /// "The next time you would draw a card this turn, instead put a card you own from outside the
    /// game into your hand": [`KeywordEffect::WishUnrevealed`] into the hand with no "may", so a
    /// player with a matching card there takes one ([CR 400.11b]). With none, nothing happens.
    /// Ring of Ma'rûf.
    ///
    /// [CR 400.11b]: https://yawgatog.com/resources/magic-rules/#R40011b
    PutFromOutsideUnrevealed { filter: Filter },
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
    /// "[Permanents] phase out until you roll a [number] or less while rolling to visit your
    /// Attractions" ([CR 610.4]): "A second one-shot effect is created immediately after the specified
    /// event. This second one-shot effect causes the permanent to phase in." No untap step phases them
    /// in before that. Only such a roll of the ability's controller does, whoever controls the
    /// permanents and whatever became of the ability's source, and another roll of a die does not. If
    /// that player made such a roll after the ability triggered, nothing phases out (see CR 610.4c).
    /// Each permanent remembers that the source phased it out
    /// ([`crate::Filter::PhasedOutWithThis`]). The outcome is the permanents that phased out. Ferris
    /// Wheel.
    ///
    /// [CR 610.4]: https://yawgatog.com/resources/magic-rules/#R6104
    PhaseOutUntilVisitRoll { objects: Objects, most: u8 },
    /// "Simultaneously, all phased-out [matching permanents] phase in and all [matching permanents]
    /// with phasing phase out." Both groups are chosen before either changes, whoever controls them,
    /// so nothing phases out and in again. What phased out indirectly, with what it was attached to,
    /// comes back with that permanent alone ([CR 702.26g]). One that can't phase in stays out, one that can't phase
    /// out stays, and one that phased out until something leaves comes back too. The outcome is the
    /// permanents that phased in or out directly. Time and Tide.
    ///
    /// [CR 702.26g]: https://yawgatog.com/resources/magic-rules/#R70226g
    PhaseSwap { filter: &'static Filter },
    /// "Only [objects] can attack during that combat phase" ([CR 508.1c]), of the combat phase that
    /// the [`TurnEffect::AdditionalPhases`] just before it added. The creatures are those it names now,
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
    /// An instruction that exiles cards face down, or puts or turns permanents face down
    /// ([`FaceDownEffect`]).
    FaceDown(FaceDownEffect),
    /// An instruction that changes which creatures attack or block, or ends the combat phase
    /// ([`CombatEffect`]).
    Combat(CombatEffect),
    /// An instruction about the next spell a player casts this turn ([`NextSpellEffect`]).
    NextSpell(NextSpellEffect),
    /// An instruction that gives permanents a designation, such as suspected or goaded, or ends
    /// one ([`DesignationEffect`]).
    Designation(DesignationEffect),
    /// "Flip a coin. The loser of the flip loses the stakes, the winner gains them and decides
    /// whether to flip again. Double the stakes with each flip" ([CR 705.2]). The controller
    /// always flips and calls, against `opponent`, and the first stakes are `life` life. Game of
    /// Chaos.
    ///
    /// [CR 705.2]: https://yawgatog.com/resources/magic-rules/#R7052
    DoublingFlips { opponent: Players, life: u8 },
    /// "[Player] mills a card, then repeats this process until a [filter] card or X cards have
    /// been put into their graveyard this way, whichever comes first" (Helm of Obedience). Each
    /// card is milled by itself, so abilities see one card at a time, and only the cards that
    /// reached that graveyard count: where they all go elsewhere, the whole library is milled. It
    /// stops at the end of the library too. The outcome is the cards that reached the graveyard,
    /// which [`Objects::Milled`] also names.
    MillUntil {
        player: Players,
        filter: &'static Filter,
        most: Amount,
    },
    /// Each of the permanents remembers `player`, whom [`Players::Chosen`] of an ability of that
    /// permanent then names. For a permanent that an instruction has just put onto the battlefield,
    /// about a choice made before it was that object: "If they don't, return this card ... It loses
    /// 'enchant creature' and gains 'At the beginning of that player's upkeep ...'" (Takklemaggot).
    RememberPlayer { objects: Objects, player: Players },
}
