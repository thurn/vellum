//! The [`Effect`] enum: every instruction a spell or ability can give as it resolves.

use crate::{
    AbilityIx, Amount, CardDef, CastFace, CastTerms, ChosenKind, Condition, Cost, CounterKind,
    Departure, Duration, ExceptIx, ExileMatch, Filter, Found, LibraryPosition, LibraryRest,
    ManaColor, ManaSet, Modification, Objects, Players, PreventSide, Prevention, Prompt, PutOnto,
    Recipients, Regeneration, Revealed, RuleChange, Stop, Taken, TurnPhase, Types, Zone,
};

/// One or more instructions (CR 609.1). An effect does as much as possible (CR 609.3).
/// [`Objects::Target`] names nothing when the target becomes illegal (CR 608.2b).
#[derive(Clone, Copy, Debug)]
pub enum Effect {
    /// Each instruction in order ([CR 608.2c](https://yawgatog.com/resources/magic-rules/#R6082c)):
    /// "The controller of the spell or ability follows its instructions in the order written."
    Sequence(&'static [Effect]),
    /// "If [condition], [then]. Otherwise, [otherwise]." Read the condition when applied (see CR 608.2h).
    If {
        condition: Condition,
        then: &'static Effect,
        otherwise: Option<&'static Effect>,
    },
    /// "[Player] may [effect]": the player chooses as the instruction is reached
    /// ([CR 608.2d](https://yawgatog.com/resources/magic-rules/#R6082d)): "If an effect of a spell
    /// or ability offers any choices ..., the player announces these while applying the effect."
    May {
        player: Players,
        effect: &'static Effect,
    },
    /// The player may pay the cost as the effect resolves. If they do not, the effect
    /// happens (CR 118.12a). Only a player who can pay is asked (CR 118.3).
    Unless {
        effect: &'static Effect,
        player: Players,
        cost: Cost,
    },
    /// Cumulative upkeep's effect, with its ability's cost ([`crate::Ability::cumulative_upkeep`]).
    CumulativeUpkeep,
    /// "Each [player] [effect]", where the effect differs by player: within it,
    /// [`Players::ThatPlayer`] is the player it is being done for. The players take their
    /// turns at it in turn order from the active player
    /// ([CR 101.4](https://yawgatog.com/resources/magic-rules/#R1014)). An instruction that
    /// is the same for every player takes the players as its operand instead.
    ///
    /// With `starting_with_you`, "Starting with you, each player [effect]": the turn order
    /// starts from the ability's controller, whoever's turn it is.
    ForEachPlayer {
        players: Players,
        starting_with_you: bool,
        effect: &'static Effect,
    },
    /// "For each of those cards, [effect]": `effect` once for each of `objects`, read as it
    /// begins, in the order the engine holds them. Within it, [`Objects::Each`] is that object.
    ForEachObject {
        objects: Objects,
        effect: &'static Effect,
    },
    /// "[Body]. [Player] may repeat this process any number of times", or "If [condition],
    /// [do something and] repeat this process": `body` once, then again while [`Stop`] allows.
    Repeat {
        player: Players,
        body: &'static Effect,
        stop: Stop,
    },
    /// "[Player] chooses one of [objects]", as the instruction is reached (CR 608.2d): what "a card
    /// exiled with this" or "a nonland card from it" says before the card says what is done with
    /// it, which the instruction after does to [`Objects::Those`]. With `optional`, "you may": the
    /// player may choose none. With none to choose among, no one is asked and nothing is chosen
    /// ([CR 609.3](https://yawgatog.com/resources/magic-rules/#R6093)). The `prompt` is what the
    /// choice is for ([`Prompt`]): a pick of one object. With `hidden`, the pick is not revealed to
    /// the other players as it is made ([`Effect::hidden_pick`] says how), and takes up to the
    /// prompt's `most` cards one at a time, as Tooth and Nail's "put up to two creature cards
    /// from your hand onto the battlefield" does where Elvish Piper's takes one.
    Choose {
        player: Players,
        among: Objects,
        prompt: Prompt,
        optional: bool,
        hidden: bool,
    },
    /// "[Player] searches [zones] for [count] cards": the player chooses exactly `count` of
    /// `among`, or all of them if there are fewer (CR 609.3), and the instruction after does
    /// something to [`Objects::Those`]. Cards of a hidden zone are looked at, not revealed
    /// (CR 701.23e). The `prompt` names the pick, as Doomsday's and Gifts Ungiven's.
    ChooseCards {
        player: Players,
        among: Objects,
        count: Amount,
        prompt: Prompt,
    },
    /// "[Player] chooses a [kind]" as reached (CR 608.2d), kept for "the chosen name": a game
    /// card's or "another card" (CR 201.4). `among` offers only names of cards it accepts as
    /// printed, and "another card": Cabal Therapy's "Choose a nonland card name".
    ChooseValue {
        player: Players,
        kind: ChosenKind,
        among: Option<&'static Filter>,
    },
    /// One object chosen uniformly at random among `[objects]` as the instruction is reached,
    /// which the instruction after acts on as [`Objects::Those`]: "a creature card at random
    /// from your graveyard". With none to choose among, nothing is chosen
    /// ([CR 609.3](https://yawgatog.com/resources/magic-rules/#R6093)).
    ChooseAtRandom(Objects),
    /// "[Player] looks at [cards]", cards of a hidden zone
    /// ([CR 400.2](https://yawgatog.com/resources/magic-rules/#R4002)): "Hidden zones are
    /// zones in which not all players can be expected to see the cards' faces." The player
    /// knows them from then on; no one else learns anything.
    LookAt { player: Players, cards: Objects },
    /// "Counter [spell]" ([CR 701.6a](https://yawgatog.com/resources/magic-rules/#R7016a)): "To
    /// counter a spell or ability means to cancel it, removing it from the stack. It doesn't
    /// resolve and none of its effects occur. A countered spell is put into its owner's graveyard."
    Counter(Objects),
    /// "Counter [spell]. If that spell is countered this way, [put it into a zone] instead of
    /// putting it into its owner's graveyard": the second sentence changes where the first
    /// puts it ([CR 608.2c](https://yawgatog.com/resources/magic-rules/#R6082c)): "later text
    /// on the card may modify the meaning of earlier text". The engine puts a countered spell
    /// into exile or on top of its owner's library (`Zone::Exile` or `Zone::Library`) and
    /// nowhere else ([`crate::Malformed::Countered`]).
    CounterInto { spells: Objects, zone: Zone },
    /// "Copy [spells][ [count] times][, except ...]".
    /// Its rules and rulings are on the docs of `build::copy_spell_except`. `controller` is
    /// who puts the copies on the stack and controls them: [`Players::You`] but for
    /// demonstrate's chosen opponent ([`crate::Ability::DEMONSTRATE`], `build::copy_spell_for`).
    CopySpell {
        spells: Objects,
        count: Amount,
        except: Option<ExceptIx>,
        new_targets: bool,
        controller: Players,
    },
    /// "Destroy [permanents]" ([CR 701.8a](https://yawgatog.com/resources/magic-rules/#R7018a)):
    /// "To destroy a permanent, move it from the battlefield to its owner's graveyard."
    Destroy {
        objects: Objects,
        /// Whether a regeneration shield may replace the destruction.
        regeneration: Regeneration,
    },
    /// "Regenerate [permanents]": the next time each would be destroyed this turn, a
    /// regeneration shield replaces the destruction
    /// ([CR 701.19a](https://yawgatog.com/resources/magic-rules/#R70119a)): "If the effect of a
    /// resolving spell or ability regenerates a permanent, it creates a replacement effect that
    /// protects the permanent the next time it would be destroyed this turn."
    Regenerate(Objects),
    /// "Tap [permanents]" ([CR 701.26a](https://yawgatog.com/resources/magic-rules/#R70126a)).
    Tap(Objects),
    /// "[Permanents] phase out" ([CR 702.26b]): "If a permanent phases out, its status changes to
    /// “phased out.” Except for rules and effects that specifically mention phased-out
    /// permanents, a phased-out permanent is treated as though it does not exist." What is
    /// attached to them phases out with them (CR 702.26g), and they phase in during the untap
    /// step of the player who controlled them ([CR 502.1]).
    ///
    /// [CR 702.26b]: https://yawgatog.com/resources/magic-rules/#R70226b
    /// [CR 502.1]: https://yawgatog.com/resources/magic-rules/#R5021
    PhaseOut(Objects),
    /// "Untap [permanents]" (CR 701.26b).
    Untap(Objects),
    /// "Exile [objects]" ([CR 701.13a](https://yawgatog.com/resources/magic-rules/#R70113a)):
    /// "To exile an object, move it to the exile zone from wherever it is."
    Exile(Objects),
    /// Exile cards one at a time from the top of the player's library, stopping after exiling
    /// a card that satisfies `matching`, or when the library is empty. If a card matched, run
    /// `when_found` with it as [`Objects::Those`]. The outcome is those cards still in exile.
    ExileUntil {
        player: Players,
        matching: ExileMatch,
        when_found: &'static Effect,
    },
    /// "Exile [objects] until this leaves the battlefield"
    /// ([CR 610.3](https://yawgatog.com/resources/magic-rules/#R6103)): "Some one-shot
    /// effects cause an object to change zones 'until' a specified event occurs. A second
    /// one-shot effect is created immediately after the specified event. This second one-shot
    /// effect returns the object to its previous zone."
    ExileUntilThisLeaves(Objects),
    /// "Exile [cards]", by an ability of an object that has another ability referring to the cards
    /// "exiled with" it: the two are linked
    /// ([CR 607.2a](https://yawgatog.com/resources/magic-rules/#R6072a)): "The second ability
    /// refers only to cards in the exile zone that were put there as a result of an instruction to
    /// exile them in the first ability." Those cards are [`Objects::ExiledWithThis`].
    ExileLinked(Objects),
    /// "Sacrifice [permanents]": each one's controller does
    /// ([CR 701.21a](https://yawgatog.com/resources/magic-rules/#R70121a)): "To sacrifice a
    /// permanent, its controller moves it from the battlefield directly to its owner's graveyard."
    Sacrifice(Objects),
    /// "[Players] sacrifices [count] [permanents] of their choice": each chooses that many they
    /// control that the filter accepts, or all when they control no more, in turn order, and then
    /// all are sacrificed at once (CR 101.4, CR 701.21a). Barter in Blood's "Each player sacrifices
    /// two creatures of their choice", and annihilator's ([`crate::Ability::annihilator`]).
    SacrificeChosen {
        player: Players,
        filter: Filter,
        count: Amount,
        /// For a nonempty set of types, each permanent satisfies one distinct type.
        distinct_types: Types,
        /// "Another": the ability's source can't be chosen as the filter's first `AnyOf`
        /// alternative, or at all for any other filter.
        other: bool,
    },
    /// "Return [objects] to their owners' hands"
    /// ([CR 400.3](https://yawgatog.com/resources/magic-rules/#R4003)): "If an object would go to
    /// any library, graveyard, or hand other than its owner's, it goes to its owner's
    /// corresponding zone."
    ReturnToHand(Objects),
    /// "Put [objects] into their owners' graveyards" (CR 400.3), from wherever they are, by no
    /// keyword action: a card put there from exile was not destroyed, sacrificed, milled or
    /// discarded.
    PutIntoGraveyard(Objects),
    /// "Return [cards] to the battlefield under their owners' control", from whatever zone each is
    /// in ([CR 110.2a](https://yawgatog.com/resources/magic-rules/#R1102a)): "If an effect
    /// instructs a player to put an object onto the battlefield, that object enters the battlefield
    /// under that player's control unless the effect states otherwise." Each enters untapped as a
    /// new object (CR 400.7).
    ReturnToBattlefield(Objects),
    /// [`PutOnto`]: "return [objects] to the battlefield under your control", tapped or not,
    /// remembered by the ability's source or not. An instant or sorcery card stays where it
    /// is ([CR 400.4a](https://yawgatog.com/resources/magic-rules/#R4004a)): "If an instant
    /// or sorcery card would enter the battlefield, it remains in its previous zone."
    PutOntoBattlefield(&'static PutOnto),
    /// "Return [cards] to the battlefield transformed". They return under their owners'
    /// control unless `under` names a player (see CR 110.2a).
    /// ([CR 712.11a](https://yawgatog.com/resources/magic-rules/#R71211a)): "If a spell or
    /// ability puts a double-faced card onto the battlefield 'transformed' or 'converted,' it
    /// enters the battlefield with its back face up. If a player is instructed to put a card
    /// that isn't a double-faced card onto the battlefield transformed or converted, that
    /// card stays in its current zone."
    ReturnTransformed {
        cards: Objects,
        under: Option<Players>,
    },
    /// Turns a transforming permanent to its other face in place (CR 701.27a).
    Transform(Objects),
    /// "Exile them, then meld them into [result]": exiles this permanent and one permanent the
    /// filter accepts that its controller owns and controls and that has the name of the other
    /// card of this card's meld pair ([`crate::definition::Shape::Meld`]), then puts the two
    /// cards onto the battlefield as one permanent with the pair's combined back face up
    /// ([CR 701.42a]). Objects that can't be melded stay in exile ([CR 701.42c]).
    ///
    /// [CR 701.42a]: https://yawgatog.com/resources/magic-rules/#R70142a
    /// [CR 701.42c]: https://yawgatog.com/resources/magic-rules/#R70142c
    Meld(Filter),
    /// Changes a permanent's status to flipped (CR 710.4).
    Flip(Objects),
    /// Shows cards to every player without moving them (CR 701.20a).
    Reveal(Objects),
    /// "[Player] reveals cards from the top of their library until they reveal a [filter] card",
    /// then, with `then`, puts that card and the others where [`Revealed`] names. Without it
    /// the cards stay in the library for the next instruction to move.
    RevealUntil {
        player: Players,
        filter: Filter,
        then: Option<&'static Revealed>,
    },
    /// "Put [objects] into their owners' libraries [position]" (CR 400.3).
    PutIntoLibrary {
        objects: Objects,
        position: LibraryPosition,
    },
    /// "[Player] puts [count] cards from their hand on top of their library in any order",
    /// of their choice, or their whole hand if it has fewer (CR 609.3)
    /// ([CR 401.4](https://yawgatog.com/resources/magic-rules/#R4014)): "If an effect puts two
    /// or more cards in a specific position in a library at the same time, the owner of
    /// those cards may arrange them in any order."
    PutBack { player: Players, count: Amount },
    /// The player chooses any number of hand cards and their order on the library bottom (see
    /// [CR 401.4](https://yawgatog.com/resources/magic-rules/#R4014)). The outcome is the cards.
    PutAnyOnBottom { player: Players },
    /// "[Player] shuffles [cards] into their library": the cards go to their owners'
    /// libraries (CR 400.3) and each of the players shuffles
    /// ([CR 701.24a](https://yawgatog.com/resources/magic-rules/#R70124a)): "To shuffle a
    /// library or a face-down pile of cards, randomize the cards within it so that no player
    /// knows their order." A player shuffles though none of the cards were theirs
    /// ([CR 701.24d](https://yawgatog.com/resources/magic-rules/#R70124d)).
    ShuffleInto { player: Players, cards: Objects },
    /// "[Player] looks at the top [look] cards of their library", takes some into their hand
    /// ([`Taken`], which also specifies any reveals), puts `top` of them (with `top_optional`,
    /// up to `top`) on top of their library in any order, and the rest where [`LibraryRest`]
    /// names. Looking at cards of a library is an exception to
    /// [CR 401.2](https://yawgatog.com/resources/magic-rules/#R4012): "Players can't look at
    /// or change the order of cards in a library." A player looks at all of a smaller library
    /// (CR 609.3). `library` is another player's, as "target opponent's library", if it is given.
    Dig {
        player: Players,
        library: Option<&'static Players>,
        look: Amount,
        take: Taken,
        top: u8,
        top_optional: bool,
        rest: LibraryRest,
    },
    /// "[Player] looks at the top [count] cards of [library]'s library and may put them on
    /// the bottom of that library", as to fateseal, of any player's library
    /// ([CR 701.29a](https://yawgatog.com/resources/magic-rules/#R70129a)): "To 'fateseal N'
    /// means to look at the top N cards of an opponent's library, then put any number of them
    /// on the bottom of that library in any order and the rest on top of that library in any
    /// order." The engine fateseals one card ([`crate::Malformed::Fateseal`]).
    Fateseal {
        player: Players,
        library: Players,
        count: Amount,
    },
    /// "[Player] searches their library for [count] [filter] cards".
    /// Its rules and rulings are on the docs of `build::search`.
    Search {
        player: Players,
        filter: Filter,
        count: Amount,
        found: Found,
    },
    /// "[Searcher] searches [owner]'s [zones] for [count] [filter] cards", one pick over every
    /// zone, as Surgical Extraction searches "its owner's graveyard, hand, and library"
    /// (CR 701.23a). `Amount::Fixed(u8::MAX)` is "any number". The searcher looks at the cards
    /// of a hidden zone, and nobody else does. A library searched is shuffled by its owner.
    SearchZones {
        searcher: Players,
        owner: &'static Players,
        zones: &'static [Zone],
        filter: Filter,
        count: Amount,
        found: Found,
    },
    /// "[Player] draws [count] cards"
    /// ([CR 121.1](https://yawgatog.com/resources/magic-rules/#R1211)): "A player draws a
    /// card by putting the top card of their library into their hand", one at a time
    /// ([CR 121.2](https://yawgatog.com/resources/magic-rules/#R1212)).
    Draw { player: Players, count: Amount },
    /// "[Player] discards [count] cards", of that player's choice
    /// ([CR 701.9a](https://yawgatog.com/resources/magic-rules/#R7019a)): "To discard a card, move
    /// it from its owner's hand to that player's graveyard."
    /// [CR 701.9b](https://yawgatog.com/resources/magic-rules/#R7019b): "By default, effects that
    /// cause a player to discard a card allow the affected player to choose which card to discard."
    Discard { player: Players, count: Amount },
    /// "[Player] mills [count] cards"
    /// ([CR 701.17a](https://yawgatog.com/resources/magic-rules/#R70117a)): "that player puts
    /// that many cards from the top of their library into their graveyard."
    Mill { player: Players, count: Amount },
    /// "[Player] scries [count]"
    /// ([CR 701.22a](https://yawgatog.com/resources/magic-rules/#R70122a)): "To 'scry N'
    /// means to look at the top N cards of your library, then put any number of them on the
    /// bottom of your library in any order and the rest on top of your library in any order."
    Scry { player: Players, count: Amount },
    /// "[Player] surveils [count]"
    /// ([CR 701.25a](https://yawgatog.com/resources/magic-rules/#R70125a)): "look at the
    /// top N cards of your library, then put any number of them into your graveyard and
    /// the rest on top of your library in any order."
    Surveil { player: Players, count: Amount },
    /// "[Permanents] explore" ([CR 701.44a](https://yawgatog.com/resources/magic-rules/#R70144a)):
    /// "that permanent's controller reveals the top card of their library. If a land card is
    /// revealed this way, that player puts that card into their hand. Otherwise, that player puts a
    /// +1/+1 counter on the exploring permanent and may put the revealed card into their
    /// graveyard."
    Explore(Objects),
    /// "[Player] manifests dread" ([CR 701.62a](https://yawgatog.com/resources/magic-rules/#R70162a)):
    /// "Look at the top two cards of your library. Manifest one of them, then put the cards you
    /// looked at that were not manifested this way into your graveyard."
    ManifestDread(Players),
    /// "[Player] amasses [subtype] [count]" (see CR 701.47a): create the subtype's Army token
    /// if needed, choose an Army creature, put the counters on it, then add the subtype
    /// if it lacks it. Later instructions can refer to the chosen creature as
    /// [`Objects::Those`] even if the counters could not be placed (see CR 701.47c).
    Amass {
        player: Players,
        army: crate::Army,
        count: Amount,
    },
    /// "Airbend [objects]" ([CR 701.65a](https://yawgatog.com/resources/magic-rules/#R70165a)):
    /// exile them, and while each card stays exiled its owner may cast it by paying {2} rather
    /// than its mana cost ([`CastTerms::AIRBENT`]). X is then zero, no other alternative cost can
    /// be paid, and additional costs such as a kicker can. A token ceases to exist, and a land is
    /// exiled and can be neither cast nor played. A spell is exiled from the stack, not countered.
    Airbend(Objects),
    /// "Earthbend [count]" of the land `target` names (see CR 701.66a): it becomes a 0/0 land
    /// creature with haste, gets `count` +1/+1 counters, and a delayed triggered ability
    /// ([`crate::EARTHBEND_RETURN`]) returns it tapped when it dies or is put into exile.
    Earthbend { target: Objects, count: Amount },
    /// "[Player] flips a coin" ([CR 705.2](https://yawgatog.com/resources/magic-rules/#R7052)):
    /// "the player that flips the coin calls 'heads' or 'tails.' If the call matches the result,
    /// the player wins the flip. Otherwise, the player loses the flip." Whether they won is what
    /// [`Condition::WonFlip`] then reads.
    FlipCoin(Players),
    /// "Players play a Magic subgame, using their libraries as their decks." The players who did
    /// not win are available to the next instruction as [`Players::SubgameNonwinners`]. Under
    /// [CR 730.1a](https://yawgatog.com/resources/magic-rules/#R7301a), "The main game is temporarily
    /// discontinued while the subgame is in progress. It resumes when the subgame ends."
    Subgame,
    /// "This deals [amount] damage to [recipients]", to each of them
    /// ([CR 120.1](https://yawgatog.com/resources/magic-rules/#R1201)): "Objects can deal damage to
    /// battles, creatures, planeswalkers, and players." The source is the object the ability is on,
    /// or the spell ([CR 120.2b](https://yawgatog.com/resources/magic-rules/#R1202b)).
    DealDamage { to: Recipients, amount: Amount },
    /// Each permanent in `from` deals damage to a permanent simultaneously. When
    /// `amount` reads the power of `from`, it reads each source's own power.
    /// See [CR 120.2b]: "Damage may be dealt as an effect of a spell or ability."
    ///
    /// [CR 120.2b]: https://yawgatog.com/resources/magic-rules/#R1202b
    DealDamageFrom {
        from: Objects,
        to: Objects,
        amount: Amount,
    },
    /// Prevents matching damage this turn ([CR 615.1a](https://yawgatog.com/resources/magic-rules/#R6151a)):
    /// "Prevention effects use 'prevent' to indicate what damage will not be dealt."
    /// `side` and `combat_only` select the damage that counts toward `prevention`. With `from`,
    /// the controller chooses an eligible source ([CR 609.7a](https://yawgatog.com/resources/magic-rules/#R6097a)):
    /// "The source is chosen when the effect is created."
    PreventDamage {
        to: Recipients,
        prevention: Prevention,
        from: Option<&'static Filter>,
        side: PreventSide,
        combat_only: bool,
    },
    /// "[Player] gains [amount] life"
    /// ([CR 119.3](https://yawgatog.com/resources/magic-rules/#R1193)): "If an effect causes
    /// a player to gain life or lose life, that player's life total is adjusted accordingly."
    GainLife { player: Players, amount: Amount },
    /// "[Player] loses [amount] life" (CR 119.3).
    LoseLife { player: Players, amount: Amount },
    /// "[Player]'s life total becomes [amount]". Its rules are on the docs of `build::set_life`.
    SetLife { player: Players, to: Amount },
    /// "[Player] creates [count] [token] tokens[ that are tapped and attacking]"
    /// ([`super::build::create_tokens_arriving`]).
    CreateTokens {
        player: Players,
        token: &'static CardDef,
        count: Amount,
        arrival: super::Arrival,
    },
    /// "[Player] creates [count] tokens that are copies of [object][, tapped and attacking]"
    /// ([`super::build::create_copies_arriving`]).
    CreateCopies {
        player: Players,
        of: Objects,
        count: Amount,
        /// The exception of the ability's own face the copies are made with
        /// ([`crate::Face::excepts`]), or none for exact copies.
        except: Option<ExceptIx>,
        arrival: super::Arrival,
    },
    /// "[Objects] become a copy of [of]" ([`super::build::become_copy`],
    /// [`super::build::become_copy_except`]).
    BecomeCopy {
        objects: Objects,
        of: Objects,
        except: Option<ExceptIx>,
        duration: Duration,
    },
    /// A mutating creature spell merges with [objects], its target ([CR 702.140c]): "it merges
    /// with the target creature ... The spell's controller chooses whether the spell is put on
    /// top of the creature or on the bottom." The spell ability only a cast for
    /// [`crate::CastingOption::Mutate`] has.
    ///
    /// [CR 702.140c]: https://yawgatog.com/resources/magic-rules/#R702140c
    Mutate(Objects),
    /// "Put [count] [kind] counters on [objects]"
    /// ([CR 122.1](https://yawgatog.com/resources/magic-rules/#R1221)): "A counter is a
    /// marker placed on an object or player that modifies its characteristics and/or
    /// interacts with a rule, ability, or effect." Seasoned Cryomancer and Impede Momentum
    /// put stun counters on creatures.
    AddCounters {
        objects: Objects,
        kind: CounterKind,
        count: Amount,
    },
    /// "Remove [count] [kind] counters from [objects]" (CR 122.1), or all each has (CR 609.3).
    /// With no kind, counters of any kinds, which the controller of the spell or ability
    /// chooses one at a time as it resolves (CR 608.2d): Loch Mare's "Remove a counter from
    /// this creature" and Heartless Act's "Remove up to three counters from target creature",
    /// where `up_to` lets them stop early. Vampire Hexmage's "remove all counters" is
    /// [`Effect::RemoveAllCounters`].
    RemoveCounters {
        objects: Objects,
        kind: Option<CounterKind>,
        count: Amount,
        up_to: bool,
    },
    /// "Remove all counters from [objects]": every counter of every kind (CR 122.1).
    RemoveAllCounters(Objects),
    /// "Double the number of [kind] counters on [objects]"
    /// ([CR 701.10e](https://yawgatog.com/resources/magic-rules/#R70110e)): "To double the
    /// number of a kind of counters on a player or permanent, give that player or permanent as
    /// many of those counters as that player or permanent already has." With no kind, "double
    /// the number of each kind of counter on [objects]", as Ultimate Spider-Man says: each kind
    /// each permanent has is doubled on its own.
    DoubleCounters {
        objects: Objects,
        kind: Option<CounterKind>,
    },
    /// "Move a [kind] counter from [from] onto [to]" ([`super::build::move_counter`]).
    /// Graft (Aquastrand Spider, Cytoplast Manipulator), Nesting Grounds and Daghatar the
    /// Adamant use it.
    MoveCounter {
        kind: CounterKind,
        from: Objects,
        to: Objects,
    },
    /// "Put [from]'s counters on [to]" ([`super::build::put_counters_of`]): as many counters of
    /// each kind as each object of `from` has, or had as it last existed if it has left the
    /// battlefield (see CR 608.2h). They are put, not moved: `from` keeps its own. Buzzard-Wasp
    /// Colony and Hei Bai, Spirit of Balance use it.
    PutCountersOf { from: Objects, to: Objects },
    /// Put +1/+1 counters on a source that isn't monstrous and make it monstrous (CR 701.37a).
    Monstrosity(Amount),
    /// "[Player] adds [mana]" ([CR 106.3](https://yawgatog.com/resources/magic-rules/#R1063)): "A
    /// spell or ability that produces mana instructs a player to add that mana." Where the set has
    /// several kinds, the player chooses one of them.
    AddMana { player: Players, mana: ManaSet },
    /// "[Player] adds [amount] mana of [kind]", by a spell or an ability that is no mana
    /// ability, as "add an amount of {C} equal to that spell's mana value"
    /// ([CR 106.4](https://yawgatog.com/resources/magic-rules/#R1064)): "When an effect
    /// instructs a player to add mana, that mana goes into a player's mana pool." The kind
    /// is the one it names: no one chooses.
    AddManaOfKind {
        player: Players,
        kind: ManaColor,
        amount: Amount,
    },
    /// "[Player] adds [the mana ability's product]": the effect of a mana ability whose product is
    /// more than one fixed amount of one kind or one color ([`crate::Ability::mana_of`]), as "Add
    /// {W}{U}.", "Add {B} for each Swamp you control." or "Add {W}{W}, {W}{U}, or {U}{U}." say
    /// ([CR 106.3](https://yawgatog.com/resources/magic-rules/#R1063)): "A spell or ability that
    /// produces mana instructs a player to add that mana." The terms are the ability's
    /// ([`crate::Ability::product`]), each of whose kinds is chosen as [`crate::Term`] says: an
    /// effect is held by reference, and a `const fn` cannot make a reference to an effect that
    /// holds its argument, so the effect names no terms of its own.
    AddProduct { player: Players },
    /// "[Objects] get, gain or become [modifications] [duration]": a continuous effect.
    /// Its rules and rulings are on the docs of `build::modify`.
    Modify {
        objects: Objects,
        modifications: &'static [Modification],
        duration: Duration,
    },
    /// "Change the text of [objects] by replacing all instances of [words] [duration]".
    /// Its rules and rulings are on the docs of `build::change_text`.
    ChangeText {
        objects: Objects,
        words: crate::TextWords,
        duration: Duration,
    },
    /// "Exchange control of [first] and [second]". Its rules are on the docs of
    /// `build::exchange_control`.
    ExchangeControl(Objects, Objects),
    /// "Exchange life totals with [player]". Its rules are on the docs of `build::exchange_life`.
    ExchangeLife { with: Players },
    /// "Attach [objects] to [host]": an Equipment the objects name moves onto the one creature `to`
    /// names ([CR 701.3a](https://yawgatog.com/resources/magic-rules/#R7013a)): "To attach an Aura,
    /// Equipment, or Fortification to an object or player means to take it from where it currently
    /// is and put it onto that object or player." Equip's ability says it
    /// ([`crate::Ability::equip`]), and so does Thieving Skydiver's "attach it to this creature".
    Attach { objects: Objects, to: Objects },
    /// "[Rule change] [duration]": a continuous effect from a resolving spell or ability that
    /// changes a rule of the game for the players it names
    /// ([CR 613.11](https://yawgatog.com/resources/magic-rules/#R61311)): "Some continuous
    /// effects affect game rules rather than objects." Each change is numbered when the game
    /// loads the ability ([`crate::Ability::try_for_each_rule`]).
    ChangeRule {
        rule: &'static RuleChange,
        duration: Duration,
    },
    /// "Goad [objects]" ([CR 701.15a](https://yawgatog.com/resources/magic-rules/#R70115a)): it
    /// starts [`crate::GOADED`] on each creature, its ability's [`crate::Ability::rule`].
    Goad(Objects),
    /// "[Duration], whenever a player taps [tapped] for mana, that player adds an additional
    /// [added]": a continuous effect from a resolving spell or ability that creates a triggered
    /// mana ability ([CR 605.1b](https://yawgatog.com/resources/magic-rules/#R6051b)) or
    /// mana-multiplying replacement ([`crate::ManaChange`]).
    ChangeMana {
        change: &'static crate::ManaChange,
        duration: Duration,
    },
    /// "[Cards] gain flashback until end of turn. The flashback cost is equal to its mana
    /// cost": a keyword ability granted to a card that is no permanent
    /// ([CR 702.34a](https://yawgatog.com/resources/magic-rules/#R70234a)): "'Flashback
    /// [cost]' means 'You may cast this card from your graveyard if the resulting spell is an
    /// instant or sorcery spell by paying [cost] rather than paying its mana cost' and 'If the
    /// flashback cost was paid, exile this card instead of putting it anywhere else any time
    /// it would leave the stack.'" Each card's owner is the player who may cast it.
    GainFlashback(Objects),
    /// "[Player] may cast [cards] [duration]": a permission
    /// ([CR 601.3](https://yawgatog.com/resources/magic-rules/#R6013)): "A player can begin
    /// to cast a spell only if a rule or effect allows that player to cast it and no rule or
    /// effect prohibits that player from casting it." It is about each card where it is, so
    /// it ends when the card leaves that zone
    /// ([CR 400.7](https://yawgatog.com/resources/magic-rules/#R4007)), which is the whole of
    /// "for as long as that card remains exiled" ([`Duration::Indefinite`]); "this turn" is
    /// [`Duration::EndOfTurn`]. What it says of a spell cast this way is its `terms`.
    PermitCast {
        player: Players,
        cards: Objects,
        duration: Duration,
        terms: CastTerms,
    },
    /// "[Player] may cast [card]", optionally without paying its mana cost.
    /// Its rules and rulings are on the docs of `build::may_cast_free`.
    MayCast {
        player: Players,
        card: Objects,
        free: bool,
        free_below: Option<Amount>,
        copy: bool,
        face: CastFace,
        within_x: bool,
    },
    /// "[Player] untaps up to [count] [permanents]", of their choice as the instruction is reached
    /// ([CR 701.26b](https://yawgatog.com/resources/magic-rules/#R70126b)): "To untap a permanent,
    /// rotate it back to the upright position from a sideways position. Only tapped permanents can
    /// be untapped." The permanents are any the expression names, whoever controls them.
    UntapUpTo {
        player: Players,
        count: Amount,
        permanents: Objects,
    },
    /// "[When], [effect]", said in the middle of an effect: a delayed triggered ability.
    /// Its rules and rulings are on the docs of `build::delay`.
    Delay {
        ability: AbilityIx,
        carrying: Option<Amount>,
        object: Option<Objects>,
    },
    /// "Until [duration], whenever [event], [effect]": a delayed triggered ability with a
    /// stated duration, which triggers every time its event happens until that ends (CR 603.7b).
    /// Its controller and source are an [`Effect::Delay`]'s, and the ability is one of its
    /// face's, written with [`crate::Trigger::until`], as Jace, Architect of Thought's +1 is.
    GrantTrigger { ability: AbilityIx },
    /// "When [condition], [effect]", said in the middle of an effect: a reflexive triggered ability.
    /// Its rules and rulings are on the docs of `build::reflexive`.
    Reflexive {
        condition: Option<Condition>,
        ability: AbilityIx,
        carrying: Option<&'static Amount>,
    },
    /// "[Player] gets an emblem with [abilities]"
    /// ([CR 114.2](https://yawgatog.com/resources/magic-rules/#R1142)): "This means that
    /// [player] puts an emblem with [ability] into the command zone. The emblem is both
    /// owned and controlled by that player." The emblem's definition is its abilities; its
    /// card lists it among what it creates ([`CardDef::tokens`]).
    GetEmblem {
        player: Players,
        emblem: &'static CardDef,
    },
    /// "[Player] becomes the monarch" or "takes the initiative" ([`crate::PlayerDesignation`]).
    TakeDesignation {
        player: Players,
        designation: crate::PlayerDesignation,
    },
    /// "[Player] ventures into Undercity", the initiative's: nothing until a game keeps dungeons.
    VentureIntoUndercity { player: Players },
    /// The player ventures into the dungeon (CR 701.49a–c).
    Venture { player: Players },
    /// "[Player] wins the game" ([CR 104.2b](https://yawgatog.com/resources/magic-rules/#R1042b)):
    /// "An effect may state that a player wins the game."
    WinGame(Players),
    /// "[Player] loses the game" ([CR 104.3e](https://yawgatog.com/resources/magic-rules/#R1043e)):
    /// "An effect may state that a player loses the game."
    LoseGame(Players),
    /// "You control [player] during that player's next turn"
    /// ([CR 724.1](https://yawgatog.com/resources/magic-rules/#R7241)): "Some cards allow a player
    /// to control another player during that player's next turn. This effect applies to the
    /// next turn that the affected player actually takes." "You" controls what is resolving.
    ControlPlayer(Players),
    /// "[Player] takes an extra turn after this one" (CR 500.7). Add extra turns in
    /// APNAP order, newest first. May create an ability that triggers only in that turn.
    ExtraTurn(Players, Option<AbilityIx>),
    /// "That player gets an additional [step] after this step": a step added to the active
    /// player's current phase (see [CR 500.9](https://yawgatog.com/resources/magic-rules/#R5009)).
    AdditionalStep(crate::TurnStep),
    /// Adds these phases, in order, immediately after the current phase if it matches `after`
    /// (see CR 500.8). A spell may do this during another player's turn.
    ///
    /// `only` is a restriction on attacking that lasts for the first of the added phases, a
    /// combat phase, and for no other: "Only land creatures can attack during that combat
    /// phase." is that the creatures that aren't lands can't. Bumi, Unleashed.
    AdditionalPhases {
        after: TurnPhase,
        phases: &'static [TurnPhase],
        only: Option<&'static crate::RuleChange>,
    },
    /// "End the turn" ([CR 725.1](https://yawgatog.com/resources/magic-rules/#R7251)): stop
    /// resolving, exile the stack and go to cleanup. The skipped steps trigger nothing. An ability
    /// waiting for the next end step waits for the next one that begins. Triggers from ending the
    /// turn go on the stack in cleanup, where priority is followed by another cleanup step.
    EndTurn,
    /// Restarts the game and keeps the linked cards that pass the filter in exile.
    /// After mulligans the ability's controller puts those cards onto the battlefield
    /// under their control (see CR 728.4 and CR 728.5).
    RestartGame { filter: Filter },
    /// The controller may reveal a card they own from outside the game that matches
    /// `filter` and put it into their hand (see CR 400.11b).
    Wish { filter: Filter },
    /// Makes the selected permanents prepared or unprepared (see CR 723.3a–b).
    SetPrepared { objects: Objects, prepared: bool },
    /// The owners of the named cards discard them if they are still in their hands
    /// ([CR 701.9a](https://yawgatog.com/resources/magic-rules/#R7019a)): "To discard a card,
    /// move it from its owner's hand to that player's graveyard."
    DiscardCards(Objects),
    /// "[Player] may discard up to [count] cards", of that player's choice (see CR 701.9b).
    /// `Amount::Fixed(u8::MAX)` is "any number of cards".
    DiscardUpTo { player: Players, count: Amount },
    /// "[Player] gets [count] [kind] counters", including "you get {E}". Venerated Rotpriest
    /// and Caress of Phyrexia give players poison counters.
    AddPlayerCounters {
        player: Players,
        kind: CounterKind,
        count: Amount,
    },
    /// "[Player] may pay any amount of [kind]", from 0 to all they have (see CR 107.1c). The next
    /// instruction reads the number paid as [`Amount::ThatMany`]. Paying more than 0 sets
    /// [`Condition::Did`].
    MayPayAnyCounters { player: Players, kind: CounterKind },
    /// "[Player] may pay [cost]" as it resolves (see CR 118.12, CR 118.3 and CR 608.2g): mana,
    /// life ("you may pay 2 life", Arrogant Poet), mana and life together, or counters a player
    /// has ("you may pay {E}{E}{E}", Guide of Souls). It may also tap permanents ("you may tap two
    /// untapped creatures and/or Treasures you control", Rent Is Due). Only a player able to pay
    /// is asked. A payment sets [`Condition::Did`] for a following "if you do" or "when you do".
    /// The player chooses an {X} in the cost as they pay (see CR 107.3f), and the next instruction
    /// reads it as [`Amount::ThatMany`].
    MayPay { player: Players, cost: Cost },
    /// "[Player] discards [count] cards at random" (see CR 701.9b).
    DiscardAtRandom { player: Players, count: Amount },
    /// "[Player] shuffles their library" (see CR 701.24a).
    Shuffle { player: Players },
    /// "[Player] adds [amount] mana in any combination of colors", chosen on resolution.
    AddManaInAnyCombination { player: Players, amount: Amount },
    /// Records this ability's use for the turn if the preceding instruction did anything.
    MarkAbilityUsed,
    /// Adds [amount] mana of one color the player chooses on resolution (CR 608.2d).
    AddManaOfOneColor { player: Players, amount: Amount },
    /// Choose any number with total power at most the limit, then sacrifice the rest.
    KeepByPowerSacrificeRest {
        players: Players,
        among: Filter,
        limit: u8,
    },
    /// Each player keeps one permanent of `among` per type in `types`, then sacrifices the rest.
    KeepByTypeSacrificeRest {
        players: Players,
        among: Filter,
        types: &'static [Types],
    },
    /// "[Permanents] don't untap during their controller's next untap step" (see CR 502.3), as
    /// Frost Breath, Fogwalker, Sleep and exert (Glorybringer) say: a mark on each permanent,
    /// read and cleared in the untap step of whoever controls it then.
    SkipNextUntap(Objects),
    /// An instruction that a keyword or a predefined token type defines, such as bolster
    /// ([`super::KeywordEffect`]). Held by reference so that `Effect` keeps its size.
    Keyword(&'static super::KeywordEffect),
    /// "Proliferate" (see CR 701.34a): each chosen permanent and player gets one more of each
    /// kind of counter it has. The controller chooses among those with counters. Yawgmoth,
    /// Thran Physician and Atomize have it.
    Proliferate,
    /// An instruction about a spell or ability on the stack ([`super::StackEffect`]).
    OnStack(super::StackEffect),
    /// "[First] fights [second]" ([`super::build::fight`]): Prey Upon and Kraul Harpooner.
    Fight(Objects, Objects),
    /// "Adapt N" (see CR 701.46a): N +1/+1 counters if it has none. Sharktocrab and Emperor
    /// of Bones have it.
    Adapt(u8),
    /// "Unattach [objects]": each attached object becomes attached to nothing and stays on the
    /// battlefield (see CR 701.3d), as Lion Sash's reconfigure and Leech Gauntlet say.
    Unattach(Objects),
    /// "It becomes night", "it becomes day" (see CR 732.2): the game gets that designation.
    /// The Celestus and Brimstone Vandal.
    ItBecomes(super::TimeOfDay),
    /// "[Player's] speed increases by [n]" or, with a negative `by`, "reduce [player's] speed
    /// by [n]" (see CR 702.179): the inherent ability of speed (Walking Sarcophagus) and
    /// Spikeshell Harrier.
    ChangeSpeed { player: Players, by: i8 },
    /// "The Ring tempts [players]" (see CR 701.54a): Enraged Huorn and Call of the Ring.
    RingTempts(Players),
    /// "Roll a d[sides]." and its results table, one ability (see CR 706): [`super::dice`].
    /// Arcane Investigator and Component Pouch have it.
    RollDie(super::Roll),
    /// "[Player] creates [count] X/X [token] tokens, where X is [size]" ([`super::SizedTokens`]),
    /// as on Shark Typhoon and Quartzwood Crasher.
    CreateSizedTokens(&'static super::SizedTokens),
    /// "Manifest" or "cloak" cards ([`super::face_down::Manifest`]; see CR 701.40, CR 701.58).
    /// Whisperwood Elemental manifests a card and Cryptic Coat cloaks one.
    Manifest(super::face_down::Manifest),
    /// Firebending's mana, kept until end of combat (see CR 702.189a): Zuko, Exiled Prince
    /// and Firebending Student.
    AddManaUntilEndOfCombat {
        player: Players,
        color: ManaColor,
        amount: Amount,
    },
    /// "If [objects] would die this turn, exile [them] instead" or "If [objects] would leave the
    /// battlefield, exile [them] instead of putting [them] anywhere else": a replacement effect
    /// ([CR 614.1a]: "Effects that use the word 'instead' are replacement effects.") that the
    /// instruction starts as it resolves, on each permanent it names then ([CR 611.2c]). Each
    /// later move of that permanent applies it ([CR 614.6]). [`Departure::Dying`] replaces only
    /// a move to the graveyard ([CR 700.4]: "The term dies means 'is put into a graveyard from
    /// the battlefield.'") and ends with the turn. [`Departure::Leaving`] replaces every move
    /// off the battlefield. It replaces such a move whatever causes it, even when the
    /// instruction before it dealt no damage. A permanent that changes zones becomes a new
    /// object without it.
    /// Lava Coil and Elspeth's Smite say the first, and unearth and Whip of Erebos the second.
    ///
    /// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
    /// [CR 611.2c]: https://yawgatog.com/resources/magic-rules/#R6112c
    /// [CR 614.6]: https://yawgatog.com/resources/magic-rules/#R6146
    /// [CR 700.4]: https://yawgatog.com/resources/magic-rules/#R7004
    ExiledInstead { objects: Objects, of: Departure },
}
