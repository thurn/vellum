//! Triggers on a player's acts: giving a gift, discovering, clashing, scrying, surveilling,
//! expending mana and the rest of [`Acts::PLAYERS`].

use super::{Act, Acts};
use crate::effect::Players;
use crate::filter::Filter;
use crate::trigger::{ManaEvent, Subject, Trigger, TriggerEvent};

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
