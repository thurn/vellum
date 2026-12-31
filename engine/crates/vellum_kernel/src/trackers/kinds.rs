//! The closed lists of what the Trackers store keeps: the kinds keyed by permanent
//! ([`Tracker`]), the counts kept for each player ([`Count`]) and the facts kept as one bit
//! ([`TurnFlag`], [`GameFlag`]).
//!
//! Implements: none. Names the per-turn facts that card abilities query.

use crate::table::Capability;

/// A closed list of kinds the store keeps: from it the enum, its order in the store and each
/// kind's capability and words are written, so a new kind is an entry here and its reader.
/// Each entry names what a game's cards must be able to do for the kind to be kept, of the
/// type the list gives, and what it says in a save's description. A `const fn` cannot
/// enumerate an enum's variants.
macro_rules! kinds {
    (
        $(#[$enum_doc:meta])*
        $kind:ident -> $needs:ty {
            $($(#[$doc:meta])* $variant:ident = $words:literal => $capability:expr),* $(,)?
        }
    ) => {
        $(#[$enum_doc])*
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum $kind {
            $($(#[$doc])* $variant),*
        }

        impl $kind {
            /// Every kind, in the order of the store.
            pub const ALL: [$kind; [$($kind::$variant),*].len()] = [$($kind::$variant),*];

            /// What a game's cards must be able to do for it to be kept: with no card that
            /// reads it, nothing writes it.
            #[inline]
            pub const fn capability(self) -> $needs {
                match self {
                    $($kind::$variant => $capability),*
                }
            }

            /// The position of this kind in [`Self::ALL`].
            pub(crate) const fn index(self) -> usize {
                self as usize
            }

            /// What it says, as a save's description words it.
            pub(crate) fn words(self) -> &'static str {
                match self {
                    $($kind::$variant => $words),*
                }
            }
        }
    };
}

kinds! {
    /// A kind of tracker keyed by permanent: the closed list. Each is a fact about a permanent that
    /// ends with the turn, or as the permanent leaves the battlefield (see [CR 400.7]: "An object that
    /// moves from one zone to another becomes a new object with no memory of, or relation to, its
    /// previous existence.").
    ///
    /// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
    Tracker -> Capability {
        /// The permanent entered the battlefield this turn. The rules ask only of a Saga with
        /// read ahead (see CR 702.155a); a static ability may ask in its condition
        /// (`vellum_card`'s `Condition::EnteredThisTurn`).
        EnteredThisTurn = "entered this turn" => Capability::EnteredThisTurn,
        /// A loyalty ability of the permanent was activated this turn (see [CR 606.3]): "A player
        /// may activate a loyalty ability of a permanent they control any time they have
        /// priority and the stack is empty during a main phase of their turn, but only if no
        /// player has previously activated a loyalty ability of that permanent that turn."
        ///
        /// [CR 606.3]: https://yawgatog.com/resources/magic-rules/#R6063
        LoyaltyActivated = "had a loyalty ability activated this turn" => Capability::LoyaltyActivated,
        /// The permanent was declared as an attacker. A permanent put onto the battlefield
        /// attacking never "attacked" for the purposes of effects (see [CR 508.4]).
        ///
        /// [CR 508.4]: https://yawgatog.com/resources/magic-rules/#R5084
        AttackedThisTurn = "attacked this turn" => Capability::AttackedThisTurn,
    }
}

kinds! {
    /// A kind of count kept for each player: the closed list. Each is how many times
    /// something the player did happened this turn ([`Count::SpellKindsCast`] is a set of bits
    /// instead), and is kept at the place the game's table
    /// assigns it ([`crate::GameTable::tally_place`]), this turn's and last turn's apart. The
    /// first five are kept when the game's cards have the capability of their own name, the
    /// others where a card of the game reads them. New kinds are appended: the table numbers
    /// the places, so the order is not hashed, but the shared layout contract pins it.
    Count -> Option<Capability> {
        /// The spells the player cast this turn, each counted as it becomes cast (see [CR 601.2i]):
        /// "the spell becomes cast." Storm reads it, and `vellum_card`'s `Amount::SpellsCast`.
        ///
        /// [CR 601.2i]: https://yawgatog.com/resources/magic-rules/#R6012i
        SpellsCast = "spells cast this turn" => Some(Capability::SpellsCast),
        /// The cards the player drew this turn (see [CR 121.1]): "A player draws a card by putting the
        /// top card of their library into their hand." `vellum_card`'s `Amount::CardsDrawn` reads
        /// it.
        ///
        /// [CR 121.1]: https://yawgatog.com/resources/magic-rules/#R1211
        CardsDrawn = "cards drawn this turn" => Some(Capability::CardsDrawn),
        /// The cards the player drew in their most recent draw step, so that the first is
        /// told from the others (see [CR 504.1]): "First, the active player draws a card."
        /// `vellum_card`'s `Condition::DrewInDrawStep` reads it.
        ///
        /// [CR 504.1]: https://yawgatog.com/resources/magic-rules/#R5041
        DrewInDrawStep = "cards drawn in their most recent draw step" => Some(Capability::DrewInDrawStep),
        /// The creatures the player declared as attackers this turn. A creature put onto the
        /// battlefield attacking never "attacked" for effects (see [CR 508.4]).
        /// `vellum_card`'s `Condition::AttackedThisTurn` reads it.
        ///
        /// [CR 508.4]: https://yawgatog.com/resources/magic-rules/#R5084
        AttackersDeclared = "creatures declared as attackers this turn" => Some(Capability::AttackersDeclared),
        /// The life the player lost this turn, to damage, to an effect and to a payment alike
        /// (see [CR 119.3]): "If an effect causes a player to gain life or lose life, that
        /// player's life total is adjusted accordingly." A player who pays life loses it, and
        /// damage dealt to a player causes them to lose that much life (see CR 120.3a).
        /// `vellum_card`'s `Condition::LostLifeThisTurn` reads it.
        ///
        /// [CR 119.3]: https://yawgatog.com/resources/magic-rules/#R1193
        LifeLost = "life lost this turn" => Some(Capability::LifeLost),
        /// The life the player gained this turn (see [CR 119.9]): "If a player gains 0 life, no
        /// life gain event has occurred". Silversmote Ghoul's "you gained 3 or more life this
        /// turn" reads it.
        ///
        /// [CR 119.9]: https://yawgatog.com/resources/magic-rules/#R1199
        LifeGained = "life gained this turn" => None,
        /// The creatures the player controlled that died this turn, by last known information
        /// (see [CR 700.4]): "The term dies means 'is put into a graveyard from the
        /// battlefield.'" A token counts too.
        ///
        /// [CR 700.4]: https://yawgatog.com/resources/magic-rules/#R7004
        CreaturesDied = "creatures that died this turn" => None,
        /// The permanent cards put into the player's graveyard from anywhere this turn (see
        /// [CR 700.11]): "'The number of times [a player] descended this turn' means 'the number
        /// of permanent cards put into [that player's] graveyard from anywhere this turn.'"
        ///
        /// [CR 700.11]: https://yawgatog.com/resources/magic-rules/#R70011
        Descended = "times descended this turn" => None,
        /// The crimes the player committed this turn (see [CR 700.13]): "A player commits a
        /// crime as that player casts a spell, activates an ability, or puts a triggered ability
        /// on the stack and that spell or ability targets at least one opponent".
        ///
        /// [CR 700.13]: https://yawgatog.com/resources/magic-rules/#R70013
        Crimes = "crimes committed this turn" => None,
        /// The mana the player spent to cast spells this turn (see [CR 700.14]): "A player
        /// expends N if they pay a cost to cast a spell and the amount of mana that player
        /// spent this turn to cast spells prior to paying that cost was less than N and
        /// became at least N after paying that cost." Bark-Knuckle Boxer's and Junkblade
        /// Bruiser's "whenever you expend 4" read it.
        ///
        /// [CR 700.14]: https://yawgatog.com/resources/magic-rules/#R70014
        ManaSpentOnSpells = "mana spent to cast spells this turn" => None,
        /// The permanents the player sacrificed this turn, tokens included (see [CR 701.21a]):
        /// "To sacrifice a permanent, its controller moves it from the battlefield directly to
        /// its owner's graveyard." Sawblade Skinripper's "if you sacrificed one or more
        /// permanents this turn" reads it.
        ///
        /// [CR 701.21a]: https://yawgatog.com/resources/magic-rules/#R70121a
        PermanentsSacrificed = "permanents sacrificed this turn" => None,
        /// The lands that entered the battlefield under the player's control this turn, tokens
        /// included (see [CR 603.6a]): "Enters-the-battlefield abilities trigger when a
        /// permanent enters the battlefield." Earth Rumble Wrestlers's "as long as ... a land
        /// entered the battlefield under your control this turn" reads it.
        ///
        /// [CR 603.6a]: https://yawgatog.com/resources/magic-rules/#R6036a
        LandsEntered = "lands that entered the battlefield this turn" => None,
        /// The cards the player discarded this turn (see [CR 701.9a]): "To discard a card, move
        /// it from its owner's hand to that player's graveyard." A card that a replacement
        /// effect sent elsewhere was discarded too. Green Goblin, Revenant's "for each card
        /// you've discarded this turn" reads it.
        ///
        /// [CR 701.9a]: https://yawgatog.com/resources/magic-rules/#R7019a
        CardsDiscarded = "cards discarded this turn" => None,
        /// The creatures that entered the battlefield under the player's control this turn,
        /// tokens included (see [CR 603.6a]): "Enters-the-battlefield abilities trigger when a
        /// permanent enters the battlefield." Spider-UK's "if two or more creatures entered the
        /// battlefield under your control this turn" reads it.
        ///
        /// [CR 603.6a]: https://yawgatog.com/resources/magic-rules/#R6036a
        CreaturesEntered = "creatures that entered the battlefield this turn" => None,
        /// The artifacts that entered the battlefield under the player's control this turn,
        /// tokens included (see [CR 603.6a]): "Enters-the-battlefield abilities trigger when a
        /// permanent enters the battlefield." Mechan Shieldmate's "as long as an artifact entered
        /// the battlefield under your control this turn" reads it.
        ///
        /// [CR 603.6a]: https://yawgatog.com/resources/magic-rules/#R6036a
        ArtifactsEntered = "artifacts that entered the battlefield this turn" => None,
        /// Which kinds of spell the player cast this turn, of those the cards of the game ask
        /// about (`vellum_card`'s `Condition::CastSpellThisTurn`): not a count but one bit for
        /// each filter, by the number the game's table gives it
        /// ([`crate::trackers::Tallies::cast_filters`]). Each is noted as the spell becomes cast
        /// (see [CR 601.2i]): "the spell becomes cast."
        ///
        /// [CR 601.2i]: https://yawgatog.com/resources/magic-rules/#R6012i
        SpellKindsCast = "kinds of spell cast this turn, one bit each" => None,
        /// The ways of bending the player has done this turn, as the sum of their
        /// `vellum_card::Act::bend_bit`s, so one place holds the set of all four. Each is added
        /// once a turn (`vellum_rules`' `player_acted`). `vellum_card`'s `Condition::BentAll`
        /// reads it.
        Bends = "ways of bending this turn, as a set of bits" => None,
        /// The times an effect would have created one or more tokens under the player's control
        /// this turn, whether or not anything replaced them, for "the first time you would
        /// create one or more tokens each turn". Kept only in a game with
        /// [`Capability::FirstTokensEachTurn`].
        TokensCreated = "times tokens would have been created this turn" => None,
        /// Which kinds of creature the player declared as attackers this turn, of those the
        /// cards of the game ask about (`vellum_card`'s `Condition::AttackedWith`): one bit for
        /// each filter, by the number the game's table gives it
        /// ([`crate::trackers::Tallies::attack_filters`]).
        AttackerKinds = "kinds of attacker declared this turn, one bit each" => None,
        /// The combat damage the player was dealt this turn, after replacement and prevention
        /// effects (see [CR 510.2]): "Second, all combat damage that's been assigned is dealt
        /// simultaneously." Sidequest: Play Blitzball's "if a player was dealt 6 or more combat
        /// damage this turn" reads it.
        ///
        /// [CR 510.2]: https://yawgatog.com/resources/magic-rules/#R5102
        CombatDamageTaken = "combat damage dealt to them this turn" => None,
        /// Which kinds of source dealt the player combat damage this turn, of those the cards of
        /// the game ask about (`vellum_card`'s `Condition::DealtCombatDamageBy`): one bit for
        /// each filter, by the number the game's table gives it
        /// ([`crate::trackers::Tallies::damager_filters`]).
        CombatDamagerKinds = "kinds of source that dealt them combat damage this turn, one bit each" => None,
        /// The cards that left the player's graveyard this turn, for whatever zone, each counted
        /// for its owner (see [CR 404.1]): "Any object that's countered, discarded, destroyed, or
        /// sacrificed is put on top of its owner's graveyard". Essence Anchor's "if a card left
        /// your graveyard this turn" reads it.
        ///
        /// [CR 404.1]: https://yawgatog.com/resources/magic-rules/#R4041
        CardsLeftGraveyard = "cards that left their graveyard this turn" => None,
        /// The times an instruction had the player flip one or more coins this turn, for "the
        /// first time you flip one or more coins each turn". Kept only in a game with
        /// [`Capability::FirstFlipsEachTurn`].
        CoinsFlipped = "times coins were flipped this turn" => None,
        /// The exhaust abilities the player began to activate this turn, mana abilities
        /// included (see [CR 702.177b]): "Such an effect allows that action only if you haven't
        /// begun to activate an exhaust ability this turn." Elvish Refueler's "as long as you
        /// haven't activated an exhaust ability this turn" reads it.
        ///
        /// [CR 702.177b]: https://yawgatog.com/resources/magic-rules/#R702177b
        ExhaustActivations = "exhaust abilities activated this turn" => None,
        /// The equip abilities the player began to activate this turn, for "the first equip ability
        /// you activate during each of your turns". Kept only in a game with a
        /// [`crate::rule_changes::RuleKind::FirstEquipIsFree`] rule, which reads whether it is 0.
        EquipActivations = "equip abilities activated this turn" => None,
        /// The creatures the player controlled that were exiled from the battlefield this turn,
        /// tokens included. A description by card type alone "means a permanent of that card
        /// type or subtype on the battlefield" (see [CR 109.2]). Vren, the Relentless's "the
        /// number of creatures that were exiled under your opponents' control this turn" reads
        /// it.
        ///
        /// [CR 109.2]: https://yawgatog.com/resources/magic-rules/#R1092
        CreaturesExiled = "creatures of theirs exiled this turn" => None,
        /// Which kinds of permanent entered the battlefield under the player's control this turn,
        /// of those `vellum_card`'s `Condition::EnteredThisTurnUnder` and, of last turn's count,
        /// `Condition::EnteredLastTurnUnder` ask about: one bit for
        /// each filter, by its number in [`crate::trackers::Tallies::entry_filters`]. Noted as
        /// each enters (see [CR 603.6a]): "Enters-the-battlefield abilities trigger when a
        /// permanent enters the battlefield."
        ///
        /// [CR 603.6a]: https://yawgatog.com/resources/magic-rules/#R6036a
        EnteredKinds = "kinds of permanent that entered this turn, one bit each" => None,
        /// The bits of [`Count::EnteredKinds`] for which a second permanent entered too, for
        /// "another".
        EnteredKindsAgain = "kinds of permanent that entered twice this turn, one bit each" => None,
        /// Which kinds of permanent the player sacrificed this turn, of those
        /// `vellum_card`'s `Condition::SacrificedThisTurn` asks about
        /// ([`crate::trackers::Tallies::sacrifice_filters`]).
        SacrificedKinds = "kinds of permanent sacrificed this turn, one bit each" => None,
        /// The bits of [`Count::SpellKindsCast`] for which the player cast a second spell too,
        /// kept where a card asks `vellum_card`'s `Condition::FirstCastThisTurn` with
        /// `besides_this`.
        SpellKindsCastAgain = "kinds of spell cast twice this turn, one bit each" => None,
        /// [`Count::AttackerKinds`] of the current combat phase alone, for `vellum_card`'s
        /// `Condition::AttackedWithThisCombat`: the end of combat clears it
        /// ([`State::forget_combat_attackers`]).
        AttackerKindsThisCombat = "kinds of attacker declared this combat, one bit each" => None,
        /// The spells the player cast this turn from their own hand, each counted as it becomes
        /// cast (see [CR 601.2i]): "the spell becomes cast." Canyon Crab's "if you haven't cast a
        /// spell from your hand this turn" reads it.
        ///
        /// [CR 601.2i]: https://yawgatog.com/resources/magic-rules/#R6012i
        SpellsCastFromHand = "spells cast from hand this turn" => None,
        /// Whether a permanent entered the battlefield face down under the player's control this
        /// turn, or the player turned a permanent face up (see [CR 708.3] and see [CR 116.2b]):
        /// `vellum_card`'s `Condition::FaceDownPlay` reads it. It is 1 from the first such event
        /// on. It would be a [`TurnFlag`] if that byte had a bit left.
        ///
        /// [CR 708.3]: https://yawgatog.com/resources/magic-rules/#R7083
        /// [CR 116.2b]: https://yawgatog.com/resources/magic-rules/#R1162b
        FaceDownPlays = "a permanent entered face down or was turned face up this turn" => None,
        /// The noncombat damage that white sources the player controlled dealt this turn, each
        /// source judged as it deals the damage (see [CR 120.1]): "An object that deals damage is
        /// the source of that damage." This count and the four after it are one for each color,
        /// and a source of several colors adds to each of them. Temple of Power's "red sources
        /// you controlled dealt 4 or more noncombat damage this turn" reads them.
        ///
        /// [CR 120.1]: https://yawgatog.com/resources/magic-rules/#R1201
        NoncombatDamageWhite = "noncombat damage their white sources dealt this turn" => None,
        /// The same of blue sources.
        NoncombatDamageBlue = "noncombat damage their blue sources dealt this turn" => None,
        /// The same of black sources.
        NoncombatDamageBlack = "noncombat damage their black sources dealt this turn" => None,
        /// The same of red sources.
        NoncombatDamageRed = "noncombat damage their red sources dealt this turn" => None,
        /// The same of green sources.
        NoncombatDamageGreen = "noncombat damage their green sources dealt this turn" => None,
        /// The instant and sorcery spells the player cast this turn, each counted as it becomes
        /// cast (see [CR 601.2i]): "the spell becomes cast." `vellum_card`'s
        /// `Amount::YourInstantsAndSorceriesCastBefore` and `Tally::InstantsAndSorceriesCast` read
        /// it.
        ///
        /// [CR 601.2i]: https://yawgatog.com/resources/magic-rules/#R6012i
        InstantsAndSorceriesCast = "instant and sorcery spells cast this turn" => None,
        /// The creatures that left the battlefield under the player's control this turn, for
        /// whatever zone, tokens included. Each is what it was as it last existed there (see
        /// [CR 608.2h]): "the effect uses the object's last known information." Kutzil's
        /// Flanker's "for each creature that left the battlefield under your control this turn"
        /// reads it.
        ///
        /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
        CreaturesLeft = "creatures of theirs that left the battlefield this turn" => None,
        /// The sources the player controlled that dealt damage this turn, each once (see
        /// [CR 120.1]): "An object that deals damage is the source of that damage." Which they
        /// were is a record of the Effects store ([`State::note_damage_source`]), kept with
        /// [`Capability::RecordsDamageSources`]. Case of the Burning Masks's "three or more
        /// sources you controlled dealt damage this turn" reads it.
        ///
        /// [CR 120.1]: https://yawgatog.com/resources/magic-rules/#R1201
        DamageSources = "sources of theirs that dealt damage this turn" => None,
        /// The creatures the player declared as attackers this turn, each once: one already
        /// tracked as [`Tracker::AttackedThisTurn`] is not counted again, where
        /// [`Count::AttackersDeclared`] counts every declaration. A creature put onto the
        /// battlefield attacking never "attacked" for effects (see [CR 508.4]). Case of the
        /// Gateway Express's "three or more creatures attacked this turn" reads it.
        ///
        /// [CR 508.4]: https://yawgatog.com/resources/magic-rules/#R5084
        CreaturesAttacked = "creatures that attacked this turn" => None,
        /// The cards the player owns that were put into exile this turn from another zone, as a
        /// cost, by an effect or in place of another zone (see [CR 406.1]): "The exile zone is
        /// essentially a holding area for objects." A token isn't a card (see [CR 111.6]).
        /// Ashiok, Wicked Manipulator's "if a card was put into exile this turn" reads it.
        ///
        /// [CR 406.1]: https://yawgatog.com/resources/magic-rules/#R4061
        /// [CR 111.6]: https://yawgatog.com/resources/magic-rules/#R1116
        CardsPutIntoExile = "cards of theirs put into exile this turn" => None,
        /// The players this player attacked this turn, one bit for each seat (see [CR 508.6]): "A
        /// player has “attacked [a player]” if the first player declared one or more creatures as
        /// attackers attacking the second player". An attack on a planeswalker is noted for its
        /// controller too, and one on a battle is not. `vellum_card`'s
        /// `Players::OpponentsWhoAttackedYou` reads it.
        ///
        /// [CR 508.6]: https://yawgatog.com/resources/magic-rules/#R5086
        AttackedPlayers = "players they attacked this turn, one bit each" => None,
        /// The energy counters the player paid or lost this turn (see [CR 107.14]): "To pay {E}, a
        /// player removes one energy counter from themselves." Izzet Generatorium's "if you've paid
        /// or lost four or more {E} this turn" reads it.
        ///
        /// [CR 107.14]: https://yawgatog.com/resources/magic-rules/#R10714
        EnergyPaidOrLost = "energy paid or lost this turn" => None,
        /// With which kinds of source this player dealt a player combat damage this turn, of those
        /// the cards of the game ask about (`vellum_card`'s `Condition::DealtCombatDamageWith`):
        /// the bits of [`Count::CombatDamagerKinds`], kept for the player who controlled the source
        /// as it dealt the damage.
        CombatDamageDealtKinds = "kinds of source they dealt a player combat damage with this turn, one bit each" => None,
        /// [`Count::AttackedPlayers`] without the attacks on planeswalkers: the players themselves
        /// whom this player attacked this turn, one bit for each seat (see CR 508.6).
        /// `vellum_card`'s `Condition::AttackedPlayerThisTurn` reads it, and
        /// `Tally::OpponentsAttacked` counts its bits.
        AttackedPlayersThemselves = "players themselves they attacked this turn, one bit each" => None,
        /// [`Count::AttackedPlayersThemselves`] of the current combat phase alone, which the end of
        /// that phase clears ([`State::forget_combat_attackers`]). `vellum_card`'s
        /// `Condition::AttackedYouThisCombat` reads it.
        AttackedPlayersThisCombat = "players themselves they attacked this combat, one bit each" => None,
        /// What [`Count::AttackedPlayersThemselves`] was as the player's own last turn ended, one bit
        /// for each seat. It is written as that turn ends and stays through the turns of the others.
        /// `vellum_card`'s `Condition::AttackedYouLastTurn` reads it.
        AttackedPlayersOwnTurn = "players themselves they attacked during their last turn, one bit each" => None,
        /// The counters of any kind put on permanents under the player's control this turn
        /// (`vellum_card`'s `Tally::CountersPutOnYourPermanents`).
        CountersPut = "counters put on their permanents this turn" => None,
        /// The +1/+1 counters among [`Count::CountersPut`]. Fairgrounds Trumpeter's "if a +1/+1
        /// counter was put on a permanent under your control this turn" reads it.
        PlusOneCountersPut = "+1/+1 counters put on their permanents this turn" => None,
        /// The combat damage dealt to the player since their own last turn ended (`vellum_card`'s
        /// `Span::SinceYourLastTurn`). Unlike every other count, it begins again only as that
        /// player's turn ends, not as each turn does. Marchesa, Resolute Monarch's "if you haven't
        /// been dealt combat damage since your last turn" reads it.
        CombatDamageSinceOwnTurn = "combat damage dealt to them since their last turn" => None,
        /// Whether a creature or planeswalker the player controlled was dealt excess damage this
        /// turn (see CR 120.10): `vellum_card`'s `Condition::DealtExcessDamage` reads it. It is 1
        /// from the first such damage on.
        ExcessDamaged = "a creature or planeswalker of theirs was dealt excess damage this turn" => None,
        /// The activated abilities of artifacts on the battlefield the player began to activate
        /// this turn, mana abilities included, for "the first activated ability of an artifact you
        /// activate each turn" (`vellum_card`'s `CostedAbilities::FirstEachTurn`). Kept only in a
        /// game with a card that says so. A mana ability with a price may be counted twice: the
        /// rules ask only whether one came before.
        ArtifactActivations = "abilities of artifacts activated this turn" => None,
        /// All the damage the player was dealt this turn, combat damage or not, after replacement
        /// and prevention effects (`vellum_card`'s `Tally::DamageTaken`). Boarded Window's "if you
        /// were dealt 4 or more damage this turn" reads it.
        DamageTaken = "damage dealt to them this turn" => None,
        /// The +1/+1 counters the player put on creatures this turn, whoever controlled them
        /// (`vellum_card`'s `Tally::PutCounterOnCreature`). Sigardian Paladin's "as long as you've
        /// put one or more +1/+1 counters on a creature this turn" reads it.
        PlusOnePutOnCreatures = "+1/+1 counters they put on creatures this turn" => None,
        /// The total power of the attackers the player declared this combat, as each was when it
        /// became an attacking creature, from 0 to 255: `vellum_card`'s
        /// `Condition::AttackedWithTotalPower` compares it with a byte. The end of combat clears
        /// it ([`State::forget_combat_attackers`]).
        AttackedPowerThisCombat = "total power of the attackers declared this combat" => None,
        /// The times the player ventured into the dungeon this turn, into Undercity too (see
        /// [CR 701.49d]): "Venture into [quality] is a variant of venture into the dungeon."
        /// `vellum_card`'s `Governed::VentureCap` reads it.
        ///
        /// [CR 701.49d]: https://yawgatog.com/resources/magic-rules/#R70149d
        Ventures = "times they ventured into the dungeon this turn" => None,
        /// The noncombat damage the player was dealt this turn, after replacement and prevention
        /// effects (`vellum_card`'s `Tally::NoncombatDamageTaken`). Chandra's Incinerator's "the
        /// total amount of noncombat damage dealt to your opponents this turn" reads it.
        NoncombatDamageTaken = "noncombat damage dealt to them this turn" => None,
        /// The cards the player cycled this turn (see [CR 702.29a]): "Cycling is an activated
        /// ability that functions only while the card with cycling is in a player's hand."
        /// Valiant Rescuer's "whenever you cycle another card for the first time each turn"
        /// reads it, and so does `vellum_card`'s `Tally::CardsCycled`.
        ///
        /// [CR 702.29a]: https://yawgatog.com/resources/magic-rules/#R70229a
        CardsCycled = "cards cycled this turn" => None,
        /// The +1/+1 counters among [`Count::PlusOnePutOnCreatures`] that the player put on
        /// creatures they controlled (`vellum_card`'s `Tally::PlusOnePlacedOnOwnCreatures`).
        /// Iridescent Hornbeetle's "for each +1/+1 counter you've put on creatures under your
        /// control this turn" reads it.
        PlusOnePutOnOwnCreatures = "+1/+1 counters they put on their own creatures this turn" => None,
        /// The times the player investigated this turn (see [CR 701.16a]): "“Investigate” means
        /// “Create a Clue token.”" Each counts once, however many tokens it created. Erdwal
        /// Illuminator's "whenever you investigate for the first time each turn" reads it.
        ///
        /// [CR 701.16a]: https://yawgatog.com/resources/magic-rules/#R70116a
        Investigations = "times they investigated this turn" => None,
        /// The times the player surveilled this turn (see [CR 701.25a]): "To 'surveil N' means to
        /// look at the top N cards of your library, then put any number of them into your graveyard
        /// and the rest on top of your library in any order." Whispering Snitch's "whenever you
        /// surveil for the first time each turn" reads it. [`TurnFlag::Surveiled`] says only whether
        /// the player did.
        ///
        /// [CR 701.25a]: https://yawgatog.com/resources/magic-rules/#R70125a
        Surveils = "times they surveilled this turn" => None,
        /// The attackers the player declared this combat, whatever became of them since
        /// (`vellum_card`'s `Condition::AttackedAlongside`). A creature put onto the battlefield
        /// attacking is never counted (see CR 508.4). The end of combat clears it
        /// ([`State::forget_combat_attackers`]).
        AttackersDeclaredThisCombat = "creatures declared as attackers this combat" => None,
        /// The loyalty abilities of planeswalkers the player activated this turn (see [CR 606.2]).
        /// The Chain Veil's "if you didn't activate a loyalty ability of a planeswalker this turn"
        /// reads it (`vellum_card`'s `Tally::PlaneswalkerLoyaltyActivations`).
        ///
        /// [CR 606.2]: https://yawgatog.com/resources/magic-rules/#R6062
        PlaneswalkerLoyaltyActivations = "loyalty abilities of planeswalkers activated this turn" => None,
        /// The times the player searched their own library this turn (see [CR 701.23a]): "To
        /// search for a card in a zone, look at all cards in that zone (even if it's a hidden
        /// zone) and find a card that matches the given description." One that found nothing
        /// counts. Archive Trap's "if an opponent searched their library this turn" reads it
        /// (`vellum_card`'s `Tally::SearchedLibrary`).
        ///
        /// [CR 701.23a]: https://yawgatog.com/resources/magic-rules/#R70123a
        LibrarySearches = "times they searched their library this turn" => None,
        /// The noncreature permanents of the player's that a spell or ability of an opponent's
        /// destroyed this turn (see [CR 701.8b]): "The only ways a permanent can be destroyed are
        /// as a result of an effect that uses the word “destroy” or as a result of the state-based
        /// actions". Cobra Trap reads it (`vellum_card`'s `Tally::NoncreatureDestroyedByOpponent`).
        ///
        /// [CR 701.8b]: https://yawgatog.com/resources/magic-rules/#R7018b
        NoncreaturesDestroyedByOpponents = "noncreature permanents of theirs opponents destroyed this turn" => None,
        /// The creature spells the player cast this turn that a spell or ability of an opponent's
        /// countered (see [CR 701.6a]): "To counter a spell or ability means to cancel it, removing
        /// it from the stack." Summoning Trap reads it (`vellum_card`'s
        /// `Tally::CreatureSpellCounteredByOpponent`).
        ///
        /// [CR 701.6a]: https://yawgatog.com/resources/magic-rules/#R7016a
        CreatureSpellsCounteredByOpponents = "creature spells of theirs opponents countered this turn" => None,
        /// The creatures that dealt the player damage this turn, each once (see [CR 120.1]): "An
        /// object that deals damage is the source of that damage." Which they were is a record of
        /// the Effects store ([`State::note_damage_to_player`]), kept with
        /// [`Capability::CountsCreatureDealers`]. Inferno Trap's "if you've been dealt damage by two
        /// or more creatures this turn" reads it (`vellum_card`'s
        /// `Tally::DistinctCreaturesDealtDamageTo`).
        ///
        /// [CR 120.1]: https://yawgatog.com/resources/magic-rules/#R1201
        CreaturesDealingDamage = "creatures that dealt them damage this turn" => None,
        /// The dilemmas the player faced this turn (see [CR 700.17]): "An effect that refers to
        /// the number of dilemmas a player has faced in a turn counts the number of spells and/or
        /// abilities the player has chosen one or more modes for that turn." Captain Benjamin
        /// Sisko's "for each dilemma you've faced this turn" reads it (`vellum_card`'s
        /// `Tally::DilemmasFaced`).
        ///
        /// [CR 700.17]: https://yawgatog.com/resources/magic-rules/#R70017
        DilemmasFaced = "dilemmas they faced this turn" => None,
        /// The total mana value of the spells the player cast this turn, each added as it becomes
        /// cast (see [CR 601.2i]): "the spell becomes cast." Call Forth the Tempest's "the total
        /// mana value of other spells you've cast this turn" reads it (`vellum_card`'s
        /// `Tally::SpellsCastManaValue`).
        ///
        /// [CR 601.2i]: https://yawgatog.com/resources/magic-rules/#R6012i
        SpellsCastManaValue = "total mana value of spells cast this turn" => None,
        /// The activated abilities the player activated this turn that targeted a creature they
        /// controlled, each counted once its targets are chosen and its total cost is found
        /// (`vellum_card`'s `CostedAbilities::FirstTargetingOwnCreature`). Professor Hojo reads
        /// whether there was one.
        OwnCreatureAimed = "activated abilities that targeted a creature of theirs this turn" => None,
        /// The card types of the spells the player cast this turn, one bit each
        /// ([`State::note_spell_types`]), noted as each becomes cast (see [CR 601.2i]): "the spell
        /// becomes cast." April O'Neil, Hacktivist's "for each card type among spells you've cast
        /// this turn" reads it (`vellum_card`'s `Tally::SpellCardTypes`).
        ///
        /// [CR 601.2i]: https://yawgatog.com/resources/magic-rules/#R6012i
        SpellTypesCast = "card types of the spells they cast this turn, one bit each" => None,
        /// The tokens the player created this turn, each token of a stack once, as many as there
        /// were after replacement effects (`vellum_card`'s `Tally::TokensCreated`).
        /// [`Count::TokensCreated`] counts the times instead, before anything is replaced.
        TokensMade = "tokens they created this turn" => None,
        /// Which kinds of permanent the player put a counter on this turn, among those the cards of
        /// the game ask about (`vellum_card`'s `Condition::PutCounterOnThisTurn`): one bit for each
        /// filter ([`crate::trackers::Tallies::countered_filters`]).
        CounteredKinds = "kinds of permanent they put a counter on this turn, one bit each" => None,
        /// The times the player would have drawn a card this turn, whether or not anything replaced
        /// the draw, other than the first card they draw in each of their draw steps, for "the first
        /// time you would draw a card each turn except the first card you draw during each of your
        /// draw steps". Kept only in a game with [`Capability::FirstDrawsEachTurn`].
        WouldDraw = "times they would have drawn a card this turn" => None,
        /// The greatest total power of the attackers the player declared in one of the turn's
        /// earlier combats, from 0 to 255: the end of each combat keeps
        /// [`Count::AttackedPowerThisCombat`] here if it is greater
        /// ([`State::forget_combat_attackers`]). `vellum_card`'s `Ability::first_attack_with_power`,
        /// "whenever you attack with creatures with total power 12 or greater for the first time
        /// each turn", reads it.
        AttackedPowerEarlierCombats = "greatest total power of attackers declared in an earlier combat this turn" => None,
        /// The power-up abilities the player activated this turn, whatever they paid, each counted
        /// once its costs are paid (`vellum_card`'s `CostedAbilities::FirstPowerUpFree`). Kept only
        /// in a game with a card that says so, which reads whether it is 0.
        PowerUpActivations = "power-up abilities activated this turn" => None,
        /// The greatest damage that one source dealt one permanent or player at one time this turn,
        /// after replacement and prevention effects (`vellum_card`'s
        /// `Amount::GreatestDamageThisTurn`). It is no player's: the row of the player whose turn
        /// it is holds it ([`State::note_greatest_damage`]).
        GreatestDamage = "greatest damage dealt by one source to one recipient this turn" => None,
        /// The spells and abilities the player controlled that caused a player to guess or to group
        /// cards or permanents into a pile this turn, each once (`vellum_card`'s
        /// `Tally::GuessesAndPiles`). Kept only in a game with The Celestial Toymaker's "for each
        /// spell or ability that caused one or more players to guess or to group cards or
        /// permanents into a pile this turn".
        GuessesAndPiles = "spells and abilities that asked for a guess or a pile this turn" => None,
        /// The card types of the permanents the player sacrificed this turn: not a count but one bit
        /// for each type a permanent can have (see [CR 110.4]): "There are six permanent types", and
        /// kindred, a card type that a permanent may have beside one of them. Korvold, Gleeful
        /// Glutton's "for each card type among permanents you've sacrificed this turn" reads it
        /// (`vellum_card`'s `Tally::SacrificedTypes`).
        ///
        /// [CR 110.4]: https://yawgatog.com/resources/magic-rules/#R1104
        SacrificedTypes = "card types of the permanents they sacrificed this turn, one bit each" => None,
        /// The colors of the spell most recently cast this turn, one bit each, kept for the player
        /// who cast it, while every other player has none ([`State::note_last_spell_colors`]).
        /// `vellum_card`'s `Filter::SharesColorWithLastSpellCast` reads it
        /// ([`State::last_spell_colors`]).
        LastSpellColors = "colors of the spell most recently cast this turn, if they cast it, one bit each" => None,
        /// The nontoken permanents the player put onto the battlefield this turn, whoever's control
        /// they entered under (`vellum_card`'s `Tally::PutNontoken`).
        NontokensPut = "nontoken permanents they put onto the battlefield this turn" => None,
        /// What [`Count::SpellsCast`] was as the player's own last turn ended, written as
        /// [`Count::AttackedPlayersOwnTurn`] is ([`Count::of_own_last_turn`]).
        SpellsCastOwnTurn = "spells cast during their last turn" => None,
        /// What [`Count::NontokensPut`] was as the player's own last turn ended, in the same way.
        NontokensPutOwnTurn = "nontoken permanents they put onto the battlefield during their last turn" => None,
        /// The abilities of cards in a graveyard the player activated this turn (`vellum_card`'s
        /// `Tally::GraveyardActivations`), a mana ability or not. Kept only in a game with a card
        /// that asks.
        GraveyardActivations = "abilities of cards in a graveyard activated this turn" => None,
        /// The lands the player tapped for mana this turn (see CR 106.12), each tap once
        /// (`vellum_card`'s `Tally::LandsTappedForMana`). Kept only in a game with a card that asks.
        LandsTappedForMana = "lands tapped for mana this turn" => None,
        /// The times the player would have drawn the first card of their draw step this turn, whether or
        /// not anything replaced the draw: the draws that [`Count::WouldDraw`] leaves out. The two
        /// together tell "the first time you would draw a card each turn". Kept only in a game with
        /// [`Capability::FirstDrawsEachTurn`].
        WouldDrawInStep = "times they would have drawn the first card of their draw step" => None,
        /// The foretell special actions the player took this turn (see CR 702.143c), each counted
        /// once its card is in exile (`vellum_card`'s `CostedAbilities::FirstForetellEachTurn`). Kept
        /// only in a game with a card that says so, which reads whether it is 0.
        CardsForetold = "cards foretold this turn" => None,
        /// The dice the player rolled this turn, those they ignored left out (`vellum_card`'s
        /// `Tally::DiceRolled` and `TriggerEvent::RolledNthDie`). Kept only in a game with a card
        /// that asks.
        DiceRolled = "dice rolled this turn" => None,
        /// The Attractions the player visited this turn (see CR 701.52a), each object once
        /// ([`crate::State::note_visited`]), those that have left the battlefield included
        /// (`vellum_card`'s `Tally::AttractionsVisited`). Kept only in a game with a card that asks.
        AttractionsVisited = "Attractions visited this turn" => None,
    }
}

impl Count {
    /// Each count of this turn that is kept as the player's own turn ends, with the count that keeps
    /// it until their next turn ends.
    pub(crate) const OWN_TURN: [(Count, Count); 3] = [
        (
            Count::AttackedPlayersThemselves,
            Count::AttackedPlayersOwnTurn,
        ),
        (Count::SpellsCast, Count::SpellsCastOwnTurn),
        (Count::NontokensPut, Count::NontokensPutOwnTurn),
    ];

    /// The count that keeps this one of each player's own last turn (`vellum_card`'s
    /// `Span::LastOwnTurn`), if one does.
    pub(crate) fn of_own_last_turn(self) -> Option<Count> {
        (Count::OWN_TURN.iter()).find_map(|&(turn, kept)| (turn == self).then_some(kept))
    }

    /// The count of the times a player performed `act` this turn, for an act whose "for the first
    /// time each turn" (`vellum_card`'s `Trigger::takes_first_time`) is that player's first, or
    /// that a card counts (`vellum_card`'s `Tally::DilemmasFaced`).
    #[inline]
    pub const fn of_act(act: vellum_card::Act) -> Option<Count> {
        if matches!(act, vellum_card::Act::Investigate) {
            Some(Count::Investigations)
        } else if matches!(act, vellum_card::Act::Surveil) {
            Some(Count::Surveils)
        } else if matches!(act, vellum_card::Act::FacesDilemma) {
            Some(Count::DilemmasFaced)
        } else {
            None
        }
    }
}

vellum_card::bit_kinds! {
    /// A fact of a player's turn kept as one bit of a mask, where a count would cost the store
    /// room it does not have: whether it happened, not how often. The turn clears it.
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
    pub enum TurnFlag {
        /// A permanent the player controlled left the battlefield this turn, moving from the
        /// battlefield to another zone (see [CR 603.6c]): "Leaves-the-battlefield abilities
        /// trigger when a permanent moves from the battlefield to another zone". `vellum_card`'s
        /// `Condition::PermanentLeftBattlefield` reads it.
        ///
        /// [CR 603.6c]: https://yawgatog.com/resources/magic-rules/#R6036c
        LeftBattlefield,
        /// The player gained life this turn (see [CR 119.3]): "If an effect causes a player to
        /// gain life or lose life, that player's life total is adjusted accordingly."
        ///
        /// [CR 119.3]: https://yawgatog.com/resources/magic-rules/#R1193
        LifeGained,
        /// The player cast a noncreature spell this turn, counted as it becomes cast (see
        /// [CR 601.2i]): "the spell becomes cast."
        ///
        /// [CR 601.2i]: https://yawgatog.com/resources/magic-rules/#R6012i
        NoncreatureSpellCast,
        /// The player was dealt damage this turn, as bloodthirst asks (see CR 702.54a). Kept only
        /// in a game with [`Capability::DealtDamageThisTurn`].
        DealtDamage,
        /// The player's speed increased this turn: start your engines raises it at most once
        /// each turn. Kept only in a game with [`Capability::Speed`].
        SpeedIncreased,
        /// The player played a land or cast a spell from anywhere other than their hand this
        /// turn (see [CR 701.18b]): "To play a card means to play that card as a land or to cast
        /// that card as a spell, whichever is appropriate."
        ///
        /// [CR 701.18b]: https://yawgatog.com/resources/magic-rules/#R70118b
        PlayedFromElsewhere,
        /// A nonland permanent the player controlled left the battlefield this turn (see
        /// [CR 603.6c]): "Leaves-the-battlefield abilities trigger when a permanent moves from
        /// the battlefield to another zone". `vellum_card`'s `Condition::VOID` reads it.
        ///
        /// [CR 603.6c]: https://yawgatog.com/resources/magic-rules/#R6036c
        NonlandLeft,
        /// The player cast a spell for its warp cost this turn, noted as it becomes cast (see
        /// [CR 702.185c]): "This means that a spell was cast for its warp cost this turn."
        /// `vellum_card`'s `Condition::VOID` reads it.
        ///
        /// [CR 702.185c]: https://yawgatog.com/resources/magic-rules/#R702185c
        SpellWarped,
        /// The player played a land or cast a spell from exile this turn (see [CR 701.18b]: "To
        /// play a card means to play that card as a land or to cast that card as a spell,
        /// whichever is appropriate.", see CR 305.1, see CR 601.2a).
        ///
        /// [CR 701.18b]: https://yawgatog.com/resources/magic-rules/#R70118b
        PlayedFromExile,
        /// The player surveilled this turn (see [CR 701.25a]): "To 'surveil N' means to look at
        /// the top N cards of your library, then put any number of them into your graveyard and
        /// the rest on top of your library in any order."
        ///
        /// [CR 701.25a]: https://yawgatog.com/resources/magic-rules/#R70125a
        Surveiled,
        /// The player had no cards in hand as the turn began, before its first step (see CR 500.1).
        /// [`crate::State::begin_turn`] notes it. `vellum_card`'s
        /// `Condition::HadNoCardsInHandAtTurnStart` reads it.
        BeganEmptyHanded,
        /// The player scried this turn (see [CR 701.22a]): "To “scry N” means to look at the top N
        /// cards of your library, then put any number of them on the bottom of your library in any
        /// order and the rest on top of your library in any order."
        ///
        /// [CR 701.22a]: https://yawgatog.com/resources/magic-rules/#R70122a
        Scried,
        /// The player was the monarch as the turn began, before its first step (see CR 726.1).
        /// [`crate::State::begin_turn`] notes it. `vellum_card`'s `Condition::BeganAsMonarch` reads
        /// it.
        BeganAsMonarch,
    }
    /// The flag's bit in a player's mask.
    pub(crate) const fn bit(self) -> u16;
}

impl TurnFlag {
    /// What a game's cards must be able to do for the flag to be kept.
    #[inline]
    pub const fn capability(self) -> Capability {
        match self {
            TurnFlag::LeftBattlefield => Capability::LeftBattlefield,
            TurnFlag::LifeGained => Capability::LifeGained,
            TurnFlag::NoncreatureSpellCast => Capability::NoncreatureSpellsCast,
            TurnFlag::DealtDamage => Capability::DealtDamageThisTurn,
            TurnFlag::SpeedIncreased => Capability::Speed,
            TurnFlag::PlayedFromElsewhere => Capability::PlayedFromElsewhere,
            TurnFlag::NonlandLeft => Capability::NonlandLeft,
            TurnFlag::SpellWarped => Capability::SpellsWarped,
            TurnFlag::PlayedFromExile => Capability::PlayedFromExile,
            TurnFlag::Surveiled => Capability::Surveiled,
            TurnFlag::BeganEmptyHanded => Capability::BeganEmptyHanded,
            TurnFlag::Scried => Capability::Scried,
            TurnFlag::BeganAsMonarch => Capability::BeganAsMonarch,
        }
    }
}

/// A fact of a player's game kept as one bit of a byte, which the turn does not clear.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GameFlag {
    /// The player has cast a spell this game, noted as it becomes cast (see [CR 601.2i]):
    /// "the spell becomes cast."
    ///
    /// [CR 601.2i]: https://yawgatog.com/resources/magic-rules/#R6012i
    CastSpellThisGame,
}

impl GameFlag {
    /// What a game's cards must be able to do for the flag to be kept.
    #[inline]
    pub const fn capability(self) -> Capability {
        match self {
            GameFlag::CastSpellThisGame => Capability::SpellsCastThisGame,
        }
    }
}
