//! Triggers on what a player does: commits a crime, casts or copies a spell, sacrifices a
//! permanent, cycles a card, and the acts of [`TriggerEvent::Acts`]: scrying, surveilling,
//! searching one's library, activating an ability (`activations`), crewing and saddling, day and night
//! changing.

use super::{ManaEvent, Subject, Trigger, TriggerEvent};
use crate::effect::Players;
use crate::filter::Filter;

mod activations;
mod permanents;

impl Trigger {
    /// "Whenever [whose] cast or copy a spell" that `spell` accepts
    /// ([`TriggerEvent::CastsOrCopies`]), as on Witherbloom Apprentice and Archmage Emeritus.
    pub const fn casts_or_copies(whose: Players, spell: Filter) -> Trigger {
        Trigger::of(TriggerEvent::CastsOrCopies, Subject::A(spell)).whose(whose)
    }

    /// "Whenever [whose] copy a spell" that `spell` accepts ([`TriggerEvent::Copies`]), as on The
    /// Twelfth Doctor.
    pub const fn copies(whose: Players, spell: Filter) -> Trigger {
        Trigger::of(TriggerEvent::Copies, Subject::A(spell)).whose(whose)
    }

    /// "Whenever [whose] commit a crime" ([`TriggerEvent::CommitsCrime`]), as on Blood Hustler
    /// and Magda, the Hoardmaster.
    pub const fn commits_crime(whose: Players) -> Trigger {
        Trigger::of(TriggerEvent::CommitsCrime, Subject::A(Filter::Any)).whose(whose)
    }

    /// "Whenever you commit a crime": Blood Hustler, Magda, the Hoardmaster.
    pub const YOU_COMMIT_A_CRIME: Trigger = Trigger::commits_crime(Players::You);

    /// "Whenever [whose] sacrifice [subject]" ([`TriggerEvent::Sacrifices`]), as on Baloth Prime
    /// and Fleshtaker.
    pub const fn sacrifices(whose: Players, subject: Subject) -> Trigger {
        Trigger::of(TriggerEvent::Sacrifices, subject).whose(whose)
    }

    /// "When you sacrifice this while casting a spell with [keyword]"
    /// ([`TriggerEvent::SacrificedWhileCasting`]): for the keyword's own cost, for another cost of
    /// the spell or for a mana ability activated to pay for it, and whether or not the spell is
    /// cast for the keyword's cost. Foul Emissary.
    pub const fn sacrificed_while_casting(keyword: crate::ReducingKeyword) -> Trigger {
        Trigger::of(TriggerEvent::SacrificedWhileCasting(keyword), Subject::This)
            .whose(Players::You)
    }

    /// "When you cycle this card" ([`TriggerEvent::Cycles`]): the cycler is its owner, who
    /// had it in hand. Shark Typhoon and Decree of Justice have this trigger.
    pub const CYCLED: Trigger = Trigger::cycles(Players::You, Subject::This);

    /// "Whenever [whose] cycle [subject]" ([`TriggerEvent::Cycles`]), as on Lightning Rift and
    /// Astral Slide. Drake Haven's "Whenever you cycle or discard a card" uses the discard
    /// trigger, which already sees the cycling discard once.
    pub const fn cycles(whose: Players, subject: Subject) -> Trigger {
        Trigger::of(TriggerEvent::Cycles, subject).whose(whose)
    }
}

crate::bit_kinds! {
    /// An act a player or a permanent performs that no zone change, damage or life event says
    /// ([`TriggerEvent::Acts`]): what "whenever you scry", "whenever an opponent searches their
    /// library" and "whenever this creature crews a Vehicle" listen for. The rules raise each one
    /// where it happens, only in a game whose cards listen for acts.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
    #[repr(u8)]
    pub enum Act {
        /// A player scries a number above zero ([CR 701.22b]): "If a player is instructed to scry
        /// 0, no scry event occurs. Abilities that trigger whenever a player scries won't
        /// trigger." Flamespeaker Adept's and Elvish Mariner's "whenever you scry".
        ///
        /// [CR 701.22b]: https://yawgatog.com/resources/magic-rules/#R70122b
        Scry,
        /// A player chooses to put one or more cards on the bottom of their library while scrying
        /// ([CR 701.22a]): fires once per scry in which at least one card was put on the bottom,
        /// carrying the number of cards put on the bottom ([`crate::Amount::Carried`]). The
        /// Temporal Anchor's.
        ///
        /// [CR 701.22a]: https://yawgatog.com/resources/magic-rules/#R70122a
        ScryBottom,
        /// A player surveils a number above zero ([CR 701.25c]): "If a player is instructed to
        /// surveil 0, no surveil event occurs. Abilities that trigger whenever a player surveils
        /// won't trigger." Dimir Spybug's and Thoughtbound Phantasm's "whenever you surveil".
        ///
        /// [CR 701.25c]: https://yawgatog.com/resources/magic-rules/#R70125c
        Surveil,
        /// A player searches a library they own ([CR 701.23f]): "Any abilities that trigger on a
        /// library being searched will trigger." A search of another player's library is none,
        /// and a search that finds nothing still is one. Archivist of Oghma's and Wan Shi Tong,
        /// Librarian's "whenever an opponent searches their library".
        ///
        /// [CR 701.23f]: https://yawgatog.com/resources/magic-rules/#R70123f
        SearchOwnLibrary,
        /// A creature crews a Vehicle ([CR 702.122b]): "A creature 'crews a Vehicle' when it's
        /// tapped to pay the cost to activate a Vehicle's crew ability." Veteran Motorist's and
        /// Speedway Fanatic's.
        ///
        /// [CR 702.122b]: https://yawgatog.com/resources/magic-rules/#R702122b
        Crews,
        /// A creature saddles a Mount ([CR 702.171c]): "A creature 'saddles' a permanent as it's
        /// tapped to pay the cost to activate a permanent's saddle ability." Canyon Vaulter's and
        /// Reckless Velocitaur's "saddles a Mount or crews a Vehicle".
        ///
        /// [CR 702.171c]: https://yawgatog.com/resources/magic-rules/#R702171c
        Saddles,
        /// A Vehicle becomes crewed ([CR 702.122e]): "'Whenever [this Vehicle] becomes crewed'
        /// means 'Whenever a crew ability of [this Vehicle] resolves.'" Ghost Ark's and Mobilizer
        /// Mech's.
        ///
        /// [CR 702.122e]: https://yawgatog.com/resources/magic-rules/#R702122e
        BecomesCrewed,
        /// A Mount becomes saddled: its saddle ability resolves (see CR 702.171a). Alacrian
        /// Jaguar's and Bounding Felidar's.
        BecomesSaddled,
        /// Day becomes night or night becomes day ([CR 732.1a]): "The phrases 'day becomes night'
        /// and 'night becomes day' refer to the game losing the first designation and gaining the
        /// second one." Nobody acts. Firmament Sage's.
        ///
        /// [CR 732.1a]: https://yawgatog.com/resources/magic-rules/#R7321a
        DayNightChanges,
        /// A player expends N (see CR 700.14), which "whenever you expend N" names with its own
        /// number, as Bark-Knuckle Boxer's and Junkblade Bruiser's "whenever you expend 4" do;
        /// never part of an [`Acts`] set.
        Expend,
        /// A player airbends ([CR 701.65b]): "An ability that triggers whenever a player airbends
        /// triggers when that player exiles one or more objects as a result of an instruction to
        /// airbend." Avatar Aang's "whenever you waterbend, earthbend, firebend, or airbend"
        /// listens for this act and the three after it. The rules don't raise this one yet.
        ///
        /// [CR 701.65b]: https://yawgatog.com/resources/magic-rules/#R70165b
        Airbends,
        /// A player earthbends ([CR 701.66b]): "An ability that triggers whenever a player
        /// earthbends triggers when the delayed triggered ability described in rule 701.66a is
        /// created."
        ///
        /// [CR 701.66b]: https://yawgatog.com/resources/magic-rules/#R70166b
        Earthbends,
        /// A player firebends ([CR 702.189b]): "An ability that triggers whenever a player
        /// firebends triggers whenever a firebending ability they control resolves."
        ///
        /// [CR 702.189b]: https://yawgatog.com/resources/magic-rules/#R702189b
        Firebends,
        /// A player waterbends ([CR 701.67c]): "An ability that triggers whenever a player
        /// waterbends triggers whenever that player pays a waterbend cost, regardless of how
        /// they paid that cost."
        ///
        /// [CR 701.67c]: https://yawgatog.com/resources/magic-rules/#R70167c
        Waterbends,
        /// A player activates an exhaust ability that isn't a mana ability
        /// ([CR 702.177a]): "'Exhaust — [Cost]: [Effect]' means '[Cost]: [Effect]. Activate only
        /// once.'" It happens once the costs are paid, so an ability that triggers on it goes on
        /// the stack above the exhaust ability and resolves first. The trigger records that
        /// ability, which "copy it" names ([`crate::Objects::TriggeredOn`]).
        ///
        /// [CR 702.177a]: https://yawgatog.com/resources/magic-rules/#R702177a
        ActivatesExhaust,
        /// A player activates an exhaust ability that is a mana ability. It never uses the stack
        /// (see CR 605.3b), so there is no ability on it to record, and "an exhaust ability that
        /// isn't a mana ability" listens for [`Act::ActivatesExhaust`] alone.
        ActivatesExhaustMana,
        /// A player forages ([CR 701.61a]): "To forage means “Exile three cards from your
        /// graveyard or sacrifice a Food.”" Raised once each time a forage cost is paid,
        /// however it is paid.
        ///
        /// [CR 701.61a]: https://yawgatog.com/resources/magic-rules/#R70161a
        Forages,
        /// A player collects evidence ([CR 701.59a]): "To “collect evidence N” means to
        /// exile any number of cards from your graveyard with total mana value N or greater."
        /// Raised once each time evidence is collected, however many cards are exiled
        /// (see CR 603.2c), whether a cost or an effect asked for it.
        ///
        /// [CR 701.59a]: https://yawgatog.com/resources/magic-rules/#R70159a
        CollectsEvidence,
        /// A player gives a gift ([CR 702.174c]): "Some effects trigger whenever a player gives a
        /// gift. Such an ability triggers whenever an instant or sorcery spell that player
        /// controls whose gift cost was paid resolves. It also triggers whenever the gift
        /// triggered ability of a permanent that player controls resolves."
        ///
        /// [CR 702.174c]: https://yawgatog.com/resources/magic-rules/#R702174c
        GivesGift,
        /// A player manifests dread ([CR 701.62b]): "An ability that triggers whenever a player
        /// manifests dread triggers after the process described in rule 701.62a is complete, even
        /// if some or all of those actions were impossible." The trigger records what the player
        /// put into their graveyard this way, which [`crate::Objects::TriggeredOn`] names: one
        /// card, both if neither could be manifested, or none. Paranormal Analyst's.
        ///
        /// [CR 701.62b]: https://yawgatog.com/resources/magic-rules/#R70162b
        ManifestsDread,
        /// A player activates an ability that isn't a mana ability ([CR 602.2]): "To activate an
        /// ability is to put it onto the stack and pay its costs". It happens once the costs are
        /// paid, so an ability that triggers on it goes on the stack above the activated one and
        /// resolves first. The trigger records that ability, which "copy that ability" names
        /// ([`crate::Objects::TriggeredOn`]). Equip, crew and loyalty abilities count, and a copy
        /// put on the stack does not ([CR 707.10]): "a copy of an activated ability isn’t
        /// activated". An exhaust ability is raised as [`Act::ActivatesExhaust`] alone, and a
        /// ninjutsu ability as [`Act::ActivatesNinjutsu`], a boast ability as
        /// [`Act::ActivatesBoast`], a power-up ability as [`Act::ActivatesPowerUp`], a loyalty
        /// ability as [`Act::ActivatesLoyalty`], an outlast ability as [`Act::ActivatesOutlast`],
        /// and embalm and eternalize as [`Act::ActivatesEmbalm`] and
        /// [`Act::ActivatesEternalize`], which a trigger on this act hears too. Ertha Jo, Frontier
        /// Mentor's.
        ///
        /// [CR 602.2]: https://yawgatog.com/resources/magic-rules/#R6022
        /// [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
        ActivatesAbility,
        /// A player solves a Case ([CR 720.3a]): "“To solve — [condition]” means “At the beginning
        /// of your end step, if [condition] and this Case is not solved, this Case becomes solved.”"
        /// The player is the controller of the ability that solved it. Raised once for each Case,
        /// as it becomes solved ([CR 720.3b]): "Once a permanent becomes solved, it stays solved
        /// until it leaves the battlefield."
        ///
        /// [CR 720.3a]: https://yawgatog.com/resources/magic-rules/#R7203a
        /// [CR 720.3b]: https://yawgatog.com/resources/magic-rules/#R7203b
        SolvesCase,
        /// A permanent explores and reveals a land card ([CR 701.44b]): "A permanent “explores”
        /// after the process described in rule 701.44a is complete, even if some or all of those
        /// actions were impossible." What was revealed counts as it was then, wherever it has
        /// gone since. The player is the one who controls the permanent, or last did. Nicanzil,
        /// Current Conductor's first ability.
        ///
        /// [CR 701.44b]: https://yawgatog.com/resources/magic-rules/#R70144b
        ExploresLand,
        /// A permanent explores and reveals a card that is no land, whether that card then stays
        /// on top or not. Nicanzil, Current Conductor's second ability.
        ExploresNonland,
        /// A permanent explores while its controller's library is empty, so that no card is
        /// revealed: it explores (see CR 701.44b), but neither a land card nor a nonland card.
        ExploresNoCard,
        /// A player discovers ([CR 701.57b]): "A player has “discovered” after the process
        /// described in 701.57a is complete, even if some or all of those actions were
        /// impossible." The trigger records the value discovered, which
        /// [`crate::Amount::Carried`] reads. Curator of Sun's Creation's.
        ///
        /// [CR 701.57b]: https://yawgatog.com/resources/magic-rules/#R70157b
        Discovers,
        /// A player proliferates ([CR 701.34a]): "To proliferate means to choose any number of
        /// permanents and/or players that have a counter, then give each one additional counter
        /// of each kind that permanent or player already has." Raised once the counters are
        /// given, each time a player proliferates, also when they chose nothing: any number may
        /// be none. Ezuri, Stalker of Spheres's and Scheming Aspirant's.
        ///
        /// [CR 701.34a]: https://yawgatog.com/resources/magic-rules/#R70134a
        Proliferates,
        /// A player shuffles their library ([CR 701.24e]): "If an effect causes a player to
        /// shuffle a library containing zero or one cards, abilities that trigger when a library
        /// is shuffled will still trigger." Cosi's Trickster's "whenever an opponent shuffles
        /// their library".
        ///
        /// [CR 701.24e]: https://yawgatog.com/resources/magic-rules/#R70124e
        ShuffleLibrary,
        /// A player shuffles their library because of a spell or ability that they control
        /// ([CR 701.24a]): "To shuffle a library or a face-down pile of cards, randomize the
        /// cards within it so that no player knows their order." Widespread Panic's "whenever
        /// a spell or ability causes its controller to shuffle their library".
        ///
        /// [CR 701.24a]: https://yawgatog.com/resources/magic-rules/#R70124a
        ShuffleLibraryByOwnEffect,
        /// A creature enlists another ([CR 702.154c]): "A creature “enlists” another creature when
        /// you pay the cost of the creature’s enlist ability by tapping the other creature." The
        /// trigger records the creature tapped. Guardian of New Benalia's "whenever this creature
        /// enlists a creature".
        ///
        /// [CR 702.154c]: https://yawgatog.com/resources/magic-rules/#R702154c
        Enlists,
        /// A player activates a ninjutsu ability ([CR 702.49a]), one its card prints or one an
        /// effect gives it: "Ninjutsu is an activated ability that functions only while the card
        /// with ninjutsu is in a player's hand." It happens once the costs are paid, as
        /// [`Act::ActivatesAbility`] says, and is raised alone: a trigger on that act hears it
        /// too. Satoru Umezawa's.
        ///
        /// [CR 702.49a]: https://yawgatog.com/resources/magic-rules/#R70249a
        ActivatesNinjutsu,
        /// A player activates a loyalty ability ([CR 606.2]): "An activated ability with a loyalty
        /// symbol in its cost is a loyalty ability." It happens once the costs are paid, as
        /// [`Act::ActivatesAbility`] says, and is raised alone: a trigger on that act hears it
        /// too. The permanent with the ability is the subject and [`crate::Objects::TriggeredOn`].
        /// Keral Keep Disciples's.
        ///
        /// [CR 606.2]: https://yawgatog.com/resources/magic-rules/#R6062
        ActivatesLoyalty,
        /// A player completes a dungeon ([CR 309.7]): "A player completes a dungeon as that
        /// dungeon card is removed from the game." Raised once for each dungeon, whether its owner
        /// ventured on from its last room or it left the game because that room's ability had
        /// left the stack. Varis, Silverymoon Ranger's and Dungeon Crawler's.
        ///
        /// [CR 309.7]: https://yawgatog.com/resources/magic-rules/#R3097
        CompletesDungeon,
        /// A player pays life, for a cost or as an effect lets them ([CR 119.4]): "If a player pays
        /// life, the payment is subtracted from their life total; in other words, the player loses
        /// that much life." Life lost to damage or to an effect is not paid, and paying 0 life is
        /// no payment. Raised once for each payment, with the life paid
        /// ([`crate::Amount::Carried`]). Font of Agonies's.
        ///
        /// [CR 119.4]: https://yawgatog.com/resources/magic-rules/#R1194
        PaysLife,
        /// A player foretells a card ([CR 702.143c]): "If an effect refers to foretelling a card, it
        /// means performing the special action associated with a foretell ability." It happens once
        /// the card is exiled, and casting that card later is no such act. Dream Devourer's.
        ///
        /// [CR 702.143c]: https://yawgatog.com/resources/magic-rules/#R702143c
        Foretells,
        /// A player activates a boast ability ([CR 702.142b]): "Effects may refer to boast
        /// abilities. If an effect refers to a creature boasting, it means its boast ability being
        /// activated." It happens once the costs are paid, as [`Act::ActivatesAbility`] says, and
        /// is raised alone: a trigger on that act hears it too. Frenzied Raider's.
        ///
        /// [CR 702.142b]: https://yawgatog.com/resources/magic-rules/#R702142b
        ActivatesBoast,
        /// A player investigates ([CR 701.16a]): "“Investigate” means “Create a Clue token.”"
        /// Raised once each time a player investigates, so three times by "investigate three
        /// times", and once however many tokens a replacement effect makes of it. An effect that
        /// creates or copies a Clue without the word is no such act. Erdwal Illuminator's.
        ///
        /// [CR 701.16a]: https://yawgatog.com/resources/magic-rules/#R70116a
        Investigate,
        /// A player activates an embalm ability ([CR 702.128a]): "Embalm is an activated ability
        /// that functions while the card with embalm is in a graveyard." It happens once the costs
        /// are paid, as [`Act::ActivatesAbility`] says, so the card is in exile already, and is
        /// raised alone: a trigger on that act hears it too. Vizier of the Anointed's.
        ///
        /// [CR 702.128a]: https://yawgatog.com/resources/magic-rules/#R702128a
        ActivatesEmbalm,
        /// A player activates an eternalize ability (see CR 702.129a), as
        /// [`Act::ActivatesEmbalm`] says of embalm.
        ActivatesEternalize,
        /// A player exerts a creature ([CR 701.43a]): "To exert a permanent, you choose to have it
        /// not untap during your next untap step." Raised each time, as it attacks or as a cost.
        /// Resolute Survivors' and Vizier of the True's "whenever you exert a creature".
        ///
        /// [CR 701.43a]: https://yawgatog.com/resources/magic-rules/#R70143a
        Exerts,
        /// A player activates a mana ability of a permanent ([CR 605.3b]): "An activated mana
        /// ability doesn't go on the stack, so it can't be targeted, countered, or otherwise
        /// responded to." There is no ability on the stack for the trigger to record, so the
        /// permanent, or for a chosen name the card, is the subject and
        /// [`crate::Objects::TriggeredOn`], as it was before its costs were paid. An exhaust mana ability is raised as this and as
        /// [`Act::ActivatesExhaustMana`]. Sarkhan's Whelp's, beside [`Act::ActivatesAbility`].
        ///
        /// [CR 605.3b]: https://yawgatog.com/resources/magic-rules/#R6053b
        ActivatesMana,
        /// A spell or ability a player controls counters a spell ([CR 701.6a]): "To counter a spell
        /// or ability means to cancel it, removing it from the stack." The player is the
        /// controller of the spell or ability that counters, a copy of one included. Raised once
        /// for each spell countered, once it has left the stack. A countered ability is no such
        /// act, nor is a spell that can't be countered, or one that doesn't resolve because its
        /// targets are illegal (see CR 608.2b). Baral, Chief of Compliance's.
        ///
        /// [CR 701.6a]: https://yawgatog.com/resources/magic-rules/#R7016a
        CountersSpell,
        /// A spell the player cast is countered ([CR 701.6a]): "To counter a spell or ability
        /// means to cancel it, removing it from the stack." It doesn't matter who controls what
        /// counters it. Raised once for each spell, once it has left the stack. A copy that
        /// nobody cast is no such spell, and neither is one that doesn't resolve because its
        /// targets are illegal (see CR 608.2b). Multani's Presence's.
        ///
        /// [CR 701.6a]: https://yawgatog.com/resources/magic-rules/#R7016a
        HasCastSpellCountered,
        /// A player activates an outlast ability ([CR 702.107a]): "“Outlast [cost]” means “[Cost],
        /// {T}: Put a +1/+1 counter on this creature. Activate only as a sorcery.”" Any ability
        /// with those words is one ([`crate::Ability::is_outlast`]), whether the permanent prints
        /// it or an effect gives it. It happens once the costs are paid, as
        /// [`Act::ActivatesAbility`] says, and is raised alone: a trigger on that act hears it
        /// too. The permanent with the ability is the subject. Herald of Anafenza's.
        ///
        /// [CR 702.107a]: https://yawgatog.com/resources/magic-rules/#R702107a
        ActivatesOutlast,
        /// A permanent is championed with another ([CR 702.72c]): "A permanent is “championed” by
        /// another permanent if the latter exiles the former as the direct result of a champion
        /// ability." The subject is the permanent exiled, as it last was on the battlefield, and
        /// the trigger is the champion's own. Mistbind Clique's.
        ///
        /// [CR 702.72c]: https://yawgatog.com/resources/magic-rules/#R70272c
        Champions,
        /// A player clashes ([CR 701.30b]): "“Clash with an opponent” means “Choose an opponent.
        /// You and that opponent each clash.”" Raised for both of them once the revealed cards are
        /// where they were put. [`crate::Condition::WonClash`] in the ability it triggers asks
        /// whether that player won. Entangling Trap's.
        ///
        /// [CR 701.30b]: https://yawgatog.com/resources/magic-rules/#R70130b
        Clashes,
        /// A player clashes and wins ([CR 701.30d]): "A player wins a clash if that player
        /// revealed a card with a higher mana value than all other cards revealed in that clash."
        /// Raised beside [`Act::Clashes`] for the winner, and for nobody after a tie. Sylvan
        /// Echoes's.
        ///
        /// [CR 701.30d]: https://yawgatog.com/resources/magic-rules/#R70130d
        WinsClash,
        /// A permanent's echo cost is paid ([CR 702.30a]), however it was paid: "when this
        /// creature's echo cost is paid". The permanent is the subject. Shah of Naar Isle.
        ///
        /// [CR 702.30a]: https://yawgatog.com/resources/magic-rules/#R70230a
        PaysEcho,
        /// A player faces a dilemma ([CR 700.17]): "A player faces a dilemma whenever they choose
        /// one or more modes for a spell or ability." Raised once for each spell or ability,
        /// however many modes were chosen, and never for a copy, whose modes nobody chooses.
        /// Seven of Nine's.
        ///
        /// [CR 700.17]: https://yawgatog.com/resources/magic-rules/#R70017
        FacesDilemma,
        /// A creature becomes tapped to pay a spell's teamwork cost (see CR 702.194a). The creature
        /// is the subject. Agent Maria Hill's.
        TapsForTeamwork,
        /// A player activates a power-up ability ([CR 702.193a]): "'Power-up — [Cost]: [Effect]'
        /// means '[Cost]: [Effect]. If this permanent entered this turn, this ability's cost is
        /// reduced by this permanent's mana cost. Activate this ability only once.'" It happens
        /// once the costs are paid, whatever was paid, as [`Act::ActivatesAbility`] says, and is
        /// raised alone: a trigger on that act hears it too. Marvel Boy, Noh-Varr's.
        ///
        /// [CR 702.193a]: https://yawgatog.com/resources/magic-rules/#R702193a
        ActivatesPowerUp,
        /// A permanent connives (see CR 701.50a), once its controller has drawn and discarded and any
        /// counters are on it. Raised once however many cards "connives N" draws, also when the
        /// permanent has left (see CR 701.50b), and never for "connives 0" ([CR 701.50e]): "If a
        /// permanent would connive 0, no connive event occurs." The permanent is the subject, and
        /// the player is the one who controls it, or last did. Glorious Purpose's.
        ///
        /// [CR 701.50e]: https://yawgatog.com/resources/magic-rules/#R70150e
        Connives,
        /// A player leaves something to chance: they discard one or more cards at random, select one
        /// or more targets at random, choose one or more modes at random, flip one or more coins or
        /// roll one or more dice. Raised once each time, however many cards, targets, modes, coins
        /// or dice there are, whether a cost or an effect asked for it. The player is the one who
        /// discards, chooses, flips or rolls. Choosing an object that is no target at random is no
        /// such act. Chira, All In's.
        Randomizes,
        /// Cards are milled in one instruction ([CR 701.17a]): "For a player to mill a number of
        /// cards, that player puts that many cards from the top of their library into their
        /// graveyard." Raised once all the players of the instruction have milled. The cards are
        /// the subject, also those that a replacement effect exiled instead, and the player is
        /// the one who milled them. It is a set of its own ([`Trigger::mills`]). Glowing One's.
        ///
        /// [CR 701.17a]: https://yawgatog.com/resources/magic-rules/#R70117a
        Milled,
        /// A player activates an ability that isn't a mana ability, and one or more permanents were
        /// sacrificed to pay its cost ([CR 602.2b]). A permanent sacrificed for a mana ability that
        /// pays for it is none of them. Raised once for each activation, beside the act that says
        /// which kind of ability it is ([`Acts::ACTIVATIONS`]). The permanent whose ability it is is
        /// the subject, as it last was if the cost sacrificed it. Ashnod the Uncaring's.
        ///
        /// [CR 602.2b]: https://yawgatog.com/resources/magic-rules/#R6022b
        ActivatesBySacrifice,
        /// A player casts a spell or activates an ability with mana from a permanent of some
        /// subtype (see CR 106.3), which "if mana from a Treasure was spent to cast it or activate
        /// it" names; never part of an [`Acts`] set. Vazi, Keen Negotiator's.
        PaysFromSubtype,
    }
    /// The act's bit in an [`Acts`] set.
    const fn bit(self) -> u64;
}

impl Act {
    /// The bit of a way of bending in the set of those a player has done this turn, which
    /// [`crate::Condition::BentAll`] asks to be [`Act::ALL_BENDS`]. None for any other act.
    pub const fn bend_bit(self) -> Option<u8> {
        match self {
            Act::Airbends => Some(1),
            Act::Earthbends => Some(1 << 1),
            Act::Firebends => Some(1 << 2),
            Act::Waterbends => Some(1 << 3),
            Act::Scry
            | Act::ScryBottom
            | Act::Surveil
            | Act::SearchOwnLibrary
            | Act::Crews
            | Act::Saddles
            | Act::BecomesCrewed
            | Act::BecomesSaddled
            | Act::DayNightChanges
            | Act::GivesGift
            | Act::ManifestsDread
            | Act::Expend
            | Act::Forages
            | Act::CollectsEvidence
            | Act::ActivatesExhaust
            | Act::ActivatesExhaustMana
            | Act::ActivatesAbility
            | Act::ActivatesBySacrifice
            | Act::SolvesCase
            | Act::ExploresLand
            | Act::ExploresNonland
            | Act::ExploresNoCard
            | Act::Discovers
            | Act::Proliferates
            | Act::ShuffleLibrary
            | Act::ShuffleLibraryByOwnEffect
            | Act::Enlists
            | Act::ActivatesNinjutsu
            | Act::ActivatesLoyalty
            | Act::CompletesDungeon
            | Act::PaysLife
            | Act::Foretells
            | Act::ActivatesBoast
            | Act::Investigate
            | Act::ActivatesEmbalm
            | Act::ActivatesEternalize
            | Act::Exerts
            | Act::ActivatesMana
            | Act::CountersSpell
            | Act::HasCastSpellCountered
            | Act::ActivatesOutlast
            | Act::Champions
            | Act::Clashes
            | Act::WinsClash
            | Act::PaysEcho
            | Act::FacesDilemma
            | Act::TapsForTeamwork
            | Act::ActivatesPowerUp
            | Act::Connives
            | Act::Randomizes
            | Act::Milled
            | Act::PaysFromSubtype => None,
        }
    }

    /// Every [`Act::bend_bit`].
    pub const ALL_BENDS: u8 = 0b1111;
}

/// The acts a [`TriggerEvent::Acts`] trigger listens for, any one of them: "whenever you scry
/// or surveil" is [`Act::Scry`] and [`Act::Surveil`]. A set holds acts of one kind: acts of
/// players ([`Acts::PLAYERS`]), acts of permanents ([`Acts::OBJECTS`]) or day and night
/// changing, never [`Act::Expend`] or [`Act::PaysFromSubtype`] (the card check refuses the others).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Acts(u64);

impl Acts {
    /// The acts a player performs, which no object does.
    pub const PLAYERS: Acts = Acts::of(Act::Scry)
        .or(Acts::of(Act::ScryBottom))
        .or(Acts::of(Act::Surveil))
        .or(Acts::of(Act::SearchOwnLibrary))
        .or(Acts::EXHAUSTS)
        .or(Acts::of(Act::GivesGift))
        .or(Acts::of(Act::Forages))
        .or(Acts::of(Act::CollectsEvidence))
        .or(Acts::of(Act::ManifestsDread))
        .or(Acts::of(Act::ActivatesAbility))
        .or(Acts::of(Act::ActivatesBySacrifice))
        .or(Acts::of(Act::SolvesCase))
        .or(Acts::of(Act::Discovers))
        .or(Acts::of(Act::Proliferates))
        .or(Acts::of(Act::ShuffleLibrary))
        .or(Acts::of(Act::ShuffleLibraryByOwnEffect))
        .or(Acts::of(Act::ActivatesNinjutsu))
        .or(Acts::of(Act::ActivatesLoyalty))
        .or(Acts::of(Act::ActivatesBoast))
        .or(Acts::of(Act::ActivatesPowerUp))
        .or(Acts::of(Act::ActivatesOutlast))
        .or(Acts::GRAVEYARD_COPIES)
        .or(Acts::of(Act::CompletesDungeon))
        .or(Acts::of(Act::PaysLife))
        .or(Acts::of(Act::Foretells))
        .or(Acts::of(Act::Investigate))
        .or(Acts::of(Act::Exerts))
        .or(Acts::of(Act::ActivatesMana))
        .or(Acts::of(Act::CountersSpell))
        .or(Acts::of(Act::HasCastSpellCountered))
        .or(Acts::of(Act::Clashes))
        .or(Acts::of(Act::WinsClash))
        .or(Acts::of(Act::FacesDilemma))
        .or(Acts::of(Act::Randomizes))
        .or(Acts::BENDS);
    /// Activating an exhaust ability, a mana ability or not.
    pub const EXHAUSTS: Acts =
        Acts::of(Act::ActivatesExhaust).or(Acts::of(Act::ActivatesExhaustMana));
    /// The four bending acts, which "whenever you waterbend, earthbend, firebend, or airbend"
    /// listens for.
    pub const BENDS: Acts = Acts::of(Act::Airbends)
        .or(Acts::of(Act::Earthbends))
        .or(Acts::of(Act::Firebends))
        .or(Acts::of(Act::Waterbends));
    /// The acts a permanent performs or has done to it: crewing, saddling, becoming crewed or
    /// saddled, enlisting, championing, exploring, conniving.
    pub const OBJECTS: Acts = Acts::of(Act::Crews)
        .or(Acts::of(Act::PaysEcho))
        .or(Acts::of(Act::Saddles))
        .or(Acts::of(Act::BecomesCrewed))
        .or(Acts::of(Act::BecomesSaddled))
        .or(Acts::of(Act::Enlists))
        .or(Acts::of(Act::Champions))
        .or(Acts::of(Act::TapsForTeamwork))
        .or(Acts::of(Act::Connives))
        .or(Acts::EXPLORES);
    /// Exploring, whatever was revealed. A permanent that explores once performs one of them.
    pub const EXPLORES: Acts = Acts::of(Act::ExploresLand)
        .or(Acts::of(Act::ExploresNonland))
        .or(Acts::of(Act::ExploresNoCard));
    /// Activating an ability that goes on the stack, of any kind that is raised apart. A mana
    /// ability is none of them.
    pub const ACTIVATIONS: Acts = Acts::of(Act::ActivatesAbility)
        .or(Acts::of(Act::ActivatesExhaust))
        .or(Acts::of(Act::ActivatesNinjutsu))
        .or(Acts::of(Act::ActivatesLoyalty))
        .or(Acts::of(Act::ActivatesBoast))
        .or(Acts::of(Act::ActivatesPowerUp))
        .or(Acts::of(Act::ActivatesOutlast))
        .or(Acts::GRAVEYARD_COPIES);
    /// Activating an eternalize or embalm ability.
    pub const GRAVEYARD_COPIES: Acts =
        Acts::of(Act::ActivatesEternalize).or(Acts::of(Act::ActivatesEmbalm));

    /// The set of one act.
    pub const fn of(act: Act) -> Acts {
        Acts(act.bit())
    }

    /// The acts of either set.
    #[must_use]
    pub const fn or(self, other: Acts) -> Acts {
        Acts(self.0 | other.0)
    }

    /// Whether `act` is in the set.
    pub const fn has(self, act: Act) -> bool {
        self.0 & Acts::of(act).0 != 0
    }

    /// Whether `act` is the one act of the set.
    pub const fn is_only(self, act: Act) -> bool {
        self.0 == Acts::of(act).0
    }

    /// Whether every act of the set is in `other`.
    pub const fn within(self, other: Acts) -> bool {
        self.0 & !other.0 == 0
    }

    /// Whether the set holds acts of one kind only: of players, of permanents, day and
    /// night changing alone or milling alone, and never [`Act::Expend`].
    pub const fn is_one_kind(self) -> bool {
        self.0 != 0
            && (self.within(Acts::PLAYERS)
                || self.within(Acts::OBJECTS)
                || self.is_only(Act::Milled)
                || self.0 == Acts::of(Act::DayNightChanges).0)
    }

    /// Whether the trigger has no object for its subject to name: every act of the set is a
    /// player's, and none is the activation of an ability whose permanent the trigger may name
    /// ([`Trigger::activates_ability_of`], [`Trigger::ACTIVATES_OWN_OUTLAST`]).
    pub const fn of_players(self) -> bool {
        self.within(Acts::PLAYERS)
            && !self.has(Act::ActivatesAbility)
            && !self.has(Act::ActivatesBySacrifice)
            && !self.has(Act::ActivatesMana)
            && !self.has(Act::ActivatesOutlast)
    }
}

impl Trigger {
    /// "Whenever [whose] [acts]" ([`TriggerEvent::Acts`]): a player's act, with no object.
    pub const fn player_acts(whose: Players, acts: Acts) -> Trigger {
        Trigger::of(TriggerEvent::Acts(acts), Subject::A(Filter::Any)).whose(whose)
    }

    /// "Whenever [whose] give a gift" ([`Act::GivesGift`]): Jolly Gerbils'.
    pub const fn gives_gift(whose: Players) -> Trigger {
        Trigger::player_acts(whose, Acts::of(Act::GivesGift))
    }

    /// "Whenever [whose] face a dilemma" ([`Act::FacesDilemma`]): Seven of Nine's.
    pub const fn faces_dilemma(whose: Players) -> Trigger {
        Trigger::player_acts(whose, Acts::of(Act::FacesDilemma))
    }

    /// "Whenever [whose] discard one or more cards at random, select one or more targets at random,
    /// choose one or more modes at random, flip one or more coins, or roll one or more dice"
    /// ([`Act::Randomizes`]): Chira, All In's.
    pub const fn random_action(whose: Players) -> Trigger {
        Trigger::player_acts(whose, Acts::of(Act::Randomizes))
    }

    /// "Whenever [whose] manifest dread" ([`Act::ManifestsDread`]): Paranormal Analyst's.
    pub const fn manifests_dread(whose: Players) -> Trigger {
        Trigger::player_acts(whose, Acts::of(Act::ManifestsDread))
    }

    /// "Whenever [whose] shuffle their library" ([`Act::ShuffleLibrary`]): Cosi's Trickster's.
    pub const fn shuffles(whose: Players) -> Trigger {
        Trigger::player_acts(whose, Acts::of(Act::ShuffleLibrary))
    }

    /// "Whenever a spell or ability causes its controller to shuffle their library", of the
    /// players `whose` ([`Act::ShuffleLibraryByOwnEffect`]): Widespread Panic's.
    pub const fn shuffles_by_own(whose: Players) -> Trigger {
        Trigger::player_acts(whose, Acts::of(Act::ShuffleLibraryByOwnEffect))
    }

    /// "Whenever [whose] discover" ([`Act::Discovers`]): Curator of Sun's Creation's. The value
    /// discovered is [`crate::Amount::Carried`].
    pub const fn discovers(whose: Players) -> Trigger {
        Trigger::player_acts(whose, Acts::of(Act::Discovers))
    }

    /// "Whenever [whose] proliferate" ([`Act::Proliferates`]): Ezuri, Stalker of Spheres's. With
    /// `in_zones(ZoneSet::GRAVEYARD)` on its ability, Voidwing Hybrid's "When you proliferate,
    /// return this card from your graveyard to your hand".
    pub const fn proliferates(whose: Players) -> Trigger {
        Trigger::player_acts(whose, Acts::of(Act::Proliferates))
    }

    /// "Whenever [whose] investigate" ([`Act::Investigate`]). With
    /// [`crate::Ability::first_time_each_turn`], Erdwal Illuminator's "Whenever you investigate for
    /// the first time each turn".
    pub const fn investigates(whose: Players) -> Trigger {
        Trigger::player_acts(whose, Acts::of(Act::Investigate))
    }

    /// "Whenever [whose] complete a dungeon" ([`Act::CompletesDungeon`]): Varis, Silverymoon
    /// Ranger's. With `in_zones(ZoneSet::GRAVEYARD)` on its ability, Dungeon Crawler's "Whenever
    /// you complete a dungeon, you may return this card from your graveyard to your hand".
    pub const fn completes_dungeon(whose: Players) -> Trigger {
        Trigger::player_acts(whose, Acts::of(Act::CompletesDungeon))
    }

    /// "Whenever [whose] pay life" ([`Act::PaysLife`]): Font of Agonies's. The life paid is
    /// [`crate::Amount::Carried`].
    pub const fn pays_life(whose: Players) -> Trigger {
        Trigger::player_acts(whose, Acts::of(Act::PaysLife))
    }

    /// "Whenever a spell these players have cast is countered" ([`Act::HasCastSpellCountered`]):
    /// Multani's Presence's.
    pub const fn has_cast_spell_countered(whose: Players) -> Trigger {
        Trigger::player_acts(whose, Acts::of(Act::HasCastSpellCountered))
    }

    /// "Whenever [whose] foretell a card" ([`Act::Foretells`]): Dream Devourer's.
    pub const fn foretells(whose: Players) -> Trigger {
        Trigger::player_acts(whose, Acts::of(Act::Foretells))
    }

    /// "When this creature's echo cost is paid" ([`Act::PaysEcho`]).
    pub const ECHO_PAID: Trigger =
        Trigger::of(TriggerEvent::Acts(Acts::of(Act::PaysEcho)), Subject::This);

    /// "Whenever [whose] exert a creature" ([`Act::Exerts`]).
    pub const fn exerts(whose: Players) -> Trigger {
        Trigger::player_acts(whose, Acts::of(Act::Exerts))
    }

    /// "Whenever a spell or ability [whose] control counters a spell" ([`Act::CountersSpell`]):
    /// Baral, Chief of Compliance's.
    pub const fn counters_a_spell(whose: Players) -> Trigger {
        Trigger::player_acts(whose, Acts::of(Act::CountersSpell))
    }

    /// "Whenever [whose] clash" ([`Act::Clashes`]): Entangling Trap's and Rebellion of the
    /// Flamekin's.
    pub const fn clashes(whose: Players) -> Trigger {
        Trigger::player_acts(whose, Acts::of(Act::Clashes))
    }

    /// "Whenever [whose] clash and win" ([`Act::WinsClash`]): Sylvan Echoes's.
    pub const fn wins_clash(whose: Players) -> Trigger {
        Trigger::player_acts(whose, Acts::of(Act::WinsClash))
    }

    /// "Whenever you forage" (see CR 701.61a).
    pub const FORAGES: Trigger = Trigger::player_acts(Players::You, Acts::of(Act::Forages));

    /// "Whenever you collect evidence" (see CR 701.59a).
    pub const COLLECTS_EVIDENCE: Trigger =
        Trigger::player_acts(Players::You, Acts::of(Act::CollectsEvidence));

    /// "Whenever [whose] scry": Flamespeaker Adept's and Elvish Mariner's.
    pub const fn scries(whose: Players) -> Trigger {
        Trigger::player_acts(whose, Acts::of(Act::Scry))
    }

    /// "Whenever [whose] choose to put one or more cards on the bottom of their library while
    /// scrying": The Temporal Anchor's.
    pub const fn scries_to_bottom(whose: Players) -> Trigger {
        Trigger::player_acts(whose, Acts::of(Act::ScryBottom))
    }

    /// "Whenever [whose] surveil": Dimir Spybug's and Thoughtbound Phantasm's. With
    /// [`crate::Ability::first_time_each_turn`], Whispering Snitch's "Whenever you surveil for the
    /// first time each turn".
    pub const fn surveils(whose: Players) -> Trigger {
        Trigger::player_acts(whose, Acts::of(Act::Surveil))
    }

    /// "Whenever [whose] scry or surveil": Matoya, Archon Elder's.
    pub const fn scries_or_surveils(whose: Players) -> Trigger {
        Trigger::player_acts(whose, Acts::of(Act::Scry).or(Acts::of(Act::Surveil)))
    }

    /// "Whenever [whose] search their library": Archivist of Oghma's and Wan Shi Tong,
    /// Librarian's "Whenever an opponent searches their library".
    pub const fn searches_library(whose: Players) -> Trigger {
        Trigger::player_acts(whose, Acts::of(Act::SearchOwnLibrary))
    }

    /// "Whenever [whose] expend N" ([`ManaEvent::Expends`]): Bark-Knuckle Boxer's and
    /// Junkblade Bruiser's "Whenever you expend 4".
    pub const fn expends(whose: Players, n: u8) -> Trigger {
        Trigger::of(
            TriggerEvent::Mana(ManaEvent::Expends(n)),
            Subject::A(Filter::Any),
        )
        .whose(whose)
    }

    /// "Whenever [whose] cast a spell or activate an ability, if mana from a [subtype] was spent to
    /// cast it or activate it" ([`ManaEvent::PaidFromSubtype`]): Vazi, Keen Negotiator's. A
    /// spell or activation was paid with mana from this subtype.
    ///
    /// It triggers once as the spell becomes cast ([CR 601.2i]) or the ability activated
    /// ([CR 602.2b]), however much of the mana that paid for it came from permanents of the
    /// subtype. What counts is what each source was as it made the mana ([CR 106.3]): "If mana is
    /// produced by an ability, the source of that mana is the source of that ability". A Treasure
    /// that was sacrificed for its mana was a Treasure then. A mana ability with a mana cost is an
    /// ability that a player activates too ([CR 605.3a]). A copy is neither cast nor activated
    /// ([CR 707.10]), and a special action is neither, so they never trigger it.
    ///
    /// The mana spent can't change afterwards, so the condition is true again as the ability
    /// resolves (see CR 603.4), whatever became of the spell. Its player is the one who paid.
    ///
    /// [CR 106.3]: https://yawgatog.com/resources/magic-rules/#R1063
    /// [CR 601.2i]: https://yawgatog.com/resources/magic-rules/#R6012i
    /// [CR 602.2b]: https://yawgatog.com/resources/magic-rules/#R6022b
    /// [CR 605.3a]: https://yawgatog.com/resources/magic-rules/#R6053a
    /// [CR 707.10]: https://yawgatog.com/resources/magic-rules/#R70710
    pub const fn pays_with_mana_from(whose: Players, subtype: crate::Subtype) -> Trigger {
        Trigger::of(
            TriggerEvent::Mana(ManaEvent::PaidFromSubtype(subtype)),
            Subject::A(Filter::Any),
        )
        .whose(whose)
    }
}
