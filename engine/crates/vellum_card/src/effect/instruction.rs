//! The [`Effect`] enum: every instruction a spell or ability can give as it resolves.

use crate::{
    AbilityIx, Amount, CardDef, CastFace, CastTerms, ChosenKind, Condition, Cost, CounterKind,
    Departure, Duration, ExceptIx, ExileMatch, Filter, Found, GraveyardKeyword, LibraryPosition,
    LibraryRest, ManaColor, ManaSet, Modification, Objects, PickLimit, Players, PreventSide,
    Prevention, Prompt, PutOnto, Recipients, Regeneration, Revealed, RuleChange, Stop, Taken,
    TurnPhase, Types, Zone,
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
    /// "[Player] may [effect]": the player chooses as the instruction is reached (see CR 608.2d).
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
    /// "Each [player] may [pay `cost`]. Then [effect]", for who did not ([`Players::Unpaid`]):
    /// each decides in turn order, then all pay at once (`build::each_may_pay`).
    EachMayPay {
        players: Players,
        cost: Cost,
        then_unpaid: &'static Effect,
    },
    /// Cumulative upkeep's effect, with its ability's cost ([`crate::Ability::cumulative_upkeep`]).
    CumulativeUpkeep,
    /// "Each [player] [effect]", where the effect differs by player: within it,
    /// [`Players::ThatPlayer`] is the player it is being done for. The players take their
    /// turns at it in turn order from the active player
    /// (see CR 101.4). An instruction that is the same for every player takes the players instead.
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
    /// "For each color, put a +1/+1 counter on a Dragon you control of that color"
    /// ([`super::build::for_each_color`]).
    ForEachColor(&'static Effect),
    /// "[Do this] or [do that]", chosen as it resolves ([`super::build::one_of`]).
    OneOf(&'static [Effect]),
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
    /// "[Player] searches [zones] for [count] cards": `count` of `among`, or as few as the
    /// [`PickLimit`] allows. The next instruction acts on
    /// [`Objects::Those`]. A hidden zone's cards are looked at, not revealed (CR 701.23e).
    ChooseCards {
        player: Players,
        among: Objects,
        count: Amount,
        limit: PickLimit,
        prompt: Prompt,
    },
    /// "[Player] chooses a [kind]" ([`super::choices`]).
    ChooseValue {
        player: Players,
        kind: ChosenKind,
        among: Option<&'static Filter>,
    },
    /// "Secretly choose Human, Merfolk, or Goblin" and "for each player, up to one ...".
    Choice(super::ChoiceEffect),
    /// One of `[objects]`, chosen uniformly at random, for the next instruction to act on as
    /// [`Objects::Those`]: "a creature card at random from your graveyard" (see CR 609.3).
    ChooseAtRandom(Objects),
    /// Makes [`Objects`] the source's "last chosen card" ([`crate::LentFrom::LastChosen`]).
    ChooseFor(Objects),
    /// "[Player] looks at [cards]", cards of a hidden zone ([`super::build::look_at`]).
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
    /// Its rules and rulings are on the docs of `build::copy_spell_except`. `controller` puts the
    /// copies on the stack: you, or demonstrate's opponent (`build::copy_spell_for`).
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
    /// "Exile [objects]" (see CR 701.13a, quoted on `build::exile`).
    Exile(Objects),
    /// "Exile cards from the top of [player]'s library until [they] exile [a matching card]", then
    /// `when_found`. Its rules are on the docs of [`ExileMatch`].
    ExileUntil {
        player: Players,
        matching: ExileMatch,
        when_found: &'static Effect,
    },
    /// "[Player] discovers [value]" ([`super::build::discover`]), and what follows of the
    /// discovered card ([`super::build::discover_then`]).
    Discover {
        player: Players,
        value: Amount,
        then: Option<&'static Effect>,
    },
    /// "Exile [objects] until this leaves the battlefield" (`build::exile_until_this_leaves`).
    ExileUntilThisLeaves(Objects),
    /// "Exile [cards]", for a linked ability to find (`build::exile_linked`).
    ExileLinked(Objects),
    /// "Sacrifice [permanents]": each one's controller does (`build::sacrifice`).
    Sacrifice(Objects),
    /// "[Players] sacrifices [count] [permanents] of their choice" (`build::sacrifice_chosen`). Each
    /// player is "that player" in the count.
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
    /// keyword action: one put there from exile was not destroyed, sacrificed, milled or discarded.
    PutIntoGraveyard(Objects),
    /// "Return [cards] to the battlefield under their owners' control":
    /// [`super::build::return_to_battlefield`].
    ReturnToBattlefield(Objects),
    /// [`PutOnto`]: [`super::build::put_onto_battlefield`].
    PutOntoBattlefield(&'static PutOnto),
    /// "Return [an Aura or Equipment card] to the battlefield attached to [a host]":
    /// [`super::build::put_onto_attached`].
    PutOntoAttached {
        put: &'static PutOnto,
        host: &'static Filter,
    },
    /// "Return [cards] to the battlefield transformed" ([`super::build::return_transformed`]),
    /// under `under`'s or their owners' control (see CR 110.2a), with `counters`, or `tapped`.
    ReturnTransformed {
        cards: Objects,
        tapped: bool,
        under: Option<Players>,
        counters: Option<(CounterKind, u8)>,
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
    /// "Turn [permanents] face up", or cards in exile, with nothing paid ([`super::build::turn_face_up`]).
    TurnFaceUp(Objects),
    /// "Turn [permanents] face down" ([`super::build::turn_face_down`]).
    TurnFaceDown(Objects),
    /// "Unlock a locked door of [Room]", with nothing paid ([`super::build::unlock_a_door`]).
    Doors {
        rooms: Objects,
        how: super::DoorChange,
    },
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
    /// [`Effect::RevealUntil`] with "until they reveal X [filter] cards": `count` is read as the
    /// instruction applies (see CR 608.2h) in place of [`Revealed::matches`], and with none
    /// wanted nothing is revealed. The Ring Goes South.
    RevealUntilCounted {
        player: Players,
        filter: Filter,
        count: Amount,
        then: &'static Revealed,
    },
    /// "Put [objects] into their owners' libraries [position]" (CR 400.3).
    PutIntoLibrary {
        objects: Objects,
        position: LibraryPosition,
    },
    /// "[Player] puts [count] cards from their hand on top of their library in any order",
    /// of their choice, or their whole hand if it has fewer (see CR 609.3, CR 401.4).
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
    /// "[Searcher] searches [owner]'s [zones] for [count] [filter] cards", one pick over them
    /// all (CR 701.23a); `Fixed(u8::MAX)` is "any number". A library searched is shuffled.
    /// With `either`, "library and/or graveyard": the searcher first says which.
    SearchZones {
        searcher: Players,
        owner: &'static Players,
        zones: &'static [Zone],
        filter: Filter,
        count: Amount,
        found: Found,
        either: bool,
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
    /// "[Permanents] explore" (see CR 701.44a): its controller reveals the top card of their
    /// library and puts a land into their hand. Otherwise the permanent gets a +1/+1 counter and
    /// they may put the card into their graveyard.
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
    /// "[Player] flips a coin" and calls it (CR 705.2). [`Condition::WonFlip`] reads the flip.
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
    /// [`Effect::DealDamage`] to a permanent, with "excess damage is dealt to that creature's
    /// controller instead" (see CR 120.4a): the permanent is dealt what is lethal and its
    /// controller the rest, at the same time. Gandalf's Sanction.
    DealDamageExcess { to: Recipients, amount: Amount },
    /// Each permanent in `from` deals damage to `to` simultaneously: a permanent, or players
    /// and permanents. When `amount` reads the power of `from`, it reads each source's own.
    /// See [CR 120.2b]: "Damage may be dealt as an effect of a spell or ability."
    ///
    /// [CR 120.2b]: https://yawgatog.com/resources/magic-rules/#R1202b
    DealDamageFrom {
        from: Objects,
        to: &'static Recipients,
        amount: Amount,
    },
    /// "[From] deals [amount] damage to [recipients] and [amount] to [recipients]" at once (see CR
    /// 120.2b, CR 608.2h), and their sum to what two parts name. `from` is [`Objects::This`] or one
    /// permanent. [`Players::ThatPlayer`] in an amount is each player it is dealt to.
    DealDamageSplit {
        from: Objects,
        parts: &'static [(Recipients, Amount)],
    },
    /// Prevents matching damage this turn ([CR 615.1a](https://yawgatog.com/resources/magic-rules/#R6151a)):
    /// "Prevention effects use 'prevent' to indicate what damage will not be dealt."
    /// `side` and `combat_only` select the damage that counts toward `prevention`. With `from`,
    /// the controller chooses an eligible source ([CR 609.7a](https://yawgatog.com/resources/magic-rules/#R6097a)):
    /// chosen "when the effect is created", but [`Prevention::AllFromSources`] chooses none.
    /// `then`: [`super::build::prevent_next_damage_then`].
    PreventDamage {
        to: Recipients,
        prevention: Prevention,
        from: Option<&'static Filter>,
        side: PreventSide,
        combat_only: bool,
        then: Option<AbilityIx>,
    },
    /// "[Player] gains [amount] life". Its rules are on the docs of `build::gain_life`.
    GainLife { player: Players, amount: Amount },
    /// "[Player] loses [amount] life" (CR 119.3).
    LoseLife { player: Players, amount: Amount },
    /// "For each [times], each [player] loses [life] life unless that player [pays `cost`]",
    /// all at once ([CR 101.4](https://yawgatog.com/resources/magic-rules/#R1014)); `cost` is
    /// a sacrifice, a discard or [`crate::CostPart::OneOf`] of those (`lose_life_unless_each`).
    LoseLifeUnlessEach {
        players: Players,
        times: &'static Amount,
        life: u8,
        cost: Cost,
    },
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
        arrival: &'static super::Arrival,
    },
    /// "[Objects] become a copy of [of]" ([`super::build::become_copy`],
    /// [`super::build::become_copy_except`]).
    BecomeCopy {
        objects: Objects,
        of: Objects,
        except: Option<ExceptIx>,
        duration: Duration,
    },
    /// A mutating creature spell merges with [objects], its target (see CR 702.140c): the spell
    /// ability only a cast for [`crate::CastingOption::Mutate`] has.
    Mutate(Objects),
    /// "Put a [kind], [kind], or [kind] counter on [objects]": its controller chooses one of
    /// `kinds` as it resolves (CR 608.2d).
    AddCounterOfChoice {
        objects: Objects,
        kinds: &'static [CounterKind],
    },
    /// "Put [count] [kind] counters on [objects]" ([`super::build::add_counters`]).
    AddCounters {
        objects: Objects,
        kind: CounterKind,
        count: Amount,
    },
    /// "Put [count] [kind] counters on [first] and [count] [kind] counters on [second]" at once
    /// ([`super::build::add_counters_to_both`]).
    AddCountersToBoth {
        first: Objects,
        second: Objects,
        kind: CounterKind,
        count: u8,
    },
    /// "Put up to [most] [kind] counters on [objects]" ([`super::build::add_counters_up_to`]).
    AddCountersUpTo {
        objects: Objects,
        kind: CounterKind,
        most: u8,
    },
    /// "[Spells] enter with [count] additional [kind] counters"
    /// ([`super::build::enters_with_additional`]).
    EntersWithAdditional {
        spells: Objects,
        kind: CounterKind,
        count: Amount,
    },
    /// "Distribute [count] [kind] counters among any number of [objects]", which are no targets.
    DistributeCounters {
        objects: Objects,
        kind: CounterKind,
        count: u8,
    },
    DistributeCountersBy {
        objects: Objects,
        kind: CounterKind,
        count: Amount,
    },
    /// "Remove [count] [kind] counters from [objects]" (CR 122.1), or all each has (CR 609.3).
    /// With no kind, counters of any kinds, which the controller of the spell or ability
    /// chooses one at a time as it resolves (CR 608.2d). `up_to` lets them stop early.
    RemoveCounters {
        objects: Objects,
        kind: Option<CounterKind>,
        count: Amount,
        up_to: bool,
    },
    /// "Remove [count] [kind] counters from [player]" ([`super::build::remove_a_player_counter`]).
    RemovePlayerCounters {
        player: Players,
        kind: Option<CounterKind>,
        count: Amount,
        up_to: bool,
    },
    /// "Remove all counters from [objects]": every counter of every kind (CR 122.1).
    RemoveAllCounters(Objects),
    /// "Double the number of [kind] counters on [objects]"
    /// (see CR 701.10e): give each as many of those counters as it already has. With no kind,
    /// "double the number of each kind of counter on [objects]": each kind on its own.
    DoubleCounters {
        objects: Objects,
        kind: Option<CounterKind>,
    },
    /// "Move a [kind] counter from [from] onto [to]" ([`super::build::move_counter`]). With no
    /// kind, "move a counter", of a kind chosen as it resolves
    /// ([`super::build::move_any_counter`]).
    MoveCounter {
        kind: Option<CounterKind>,
        from: Objects,
        to: Objects,
    },
    /// "Put [from]'s counters on [to]" ([`super::build::put_counters_of`]).
    PutCountersOf { from: Objects, to: Objects },
    /// "Move a counter of each kind not on [to] from [from] onto [to]"
    /// ([`super::build::move_one_of_each_missing_counter`]).
    MoveOneOfEachMissingCounter { from: Objects, to: Objects },
    /// "Move one or more counters from [from] onto [to]" ([`super::build::move_some_counters`]).
    MoveSomeCounters { from: Objects, to: Objects },
    /// "Put one of each of those kinds of counters on [objects]": one counter of each kind that
    /// the event put ([`super::build::put_one_of_each_triggered_kind`]).
    PutOneOfEachTriggeredCounterKind(Objects),
    /// Put +1/+1 counters on a source that isn't monstrous and make it monstrous (CR 701.37a).
    Monstrosity(Amount),
    /// "[Player] adds [mana]" (see CR 106.3). Where the set has several kinds, the player
    /// chooses one of them.
    AddMana { player: Players, mana: ManaSet },
    /// "[Player] adds [amount] mana of [kind]", by a spell or an ability that is no mana
    /// ability, as "add an amount of {C} equal to that spell's mana value"
    /// (see CR 106.4). No one chooses the kind. `spent_only` is what the mana may be spent on,
    /// if it is restricted (see CR 106.6).
    AddManaOfKind {
        player: Players,
        kind: ManaColor,
        amount: Amount,
        spent_only: Option<&'static crate::ManaRestriction>,
    },
    /// "[Player] adds [the mana ability's product]": the effect of a mana ability whose product is
    /// more than one fixed amount of one kind or one color ([`crate::Ability::mana_of`]), as "Add
    /// {B} for each Swamp you control." (see CR 106.3). [`crate::Ability::product`] has the terms.
    AddProduct { player: Players },
    /// "[Objects] gain your choice of [keyword] or [keyword] [duration]": [`super::ByChoice`].
    ModifyByChoice(super::ByChoice),
    /// "[Objects] get, gain or become [modifications] [duration]" (see `build::modify`).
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
    /// "Exchange control of [first] and [second]". See `build::exchange_control`.
    ExchangeControl(Objects, Objects),
    /// "Exchange life totals with [player]". Its rules are on the docs of `build::exchange_life`.
    ExchangeLife { with: Players },
    /// "Attach [objects] to [host]": an Equipment the objects name moves onto the one creature `to`
    /// names (see CR 701.3a). Equip's ability says it ([`crate::Ability::equip`]).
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
    /// "Goad [objects]" (see CR 701.15a): it starts [`crate::GOADED`], its ability's rule.
    Goad(Objects),
    /// "[Duration], whenever a player taps [tapped] for mana, that player adds an additional
    /// [added]": a continuous effect from a resolving spell or ability that creates a triggered
    /// mana ability ([CR 605.1b](https://yawgatog.com/resources/magic-rules/#R6051b)) or
    /// mana-multiplying replacement ([`crate::ManaChange`]).
    ChangeMana {
        change: &'static crate::ManaChange,
        duration: Duration,
    },
    /// A lasting change of damage (see CR 614.1a); its rules are on its definition check.
    ReplaceDamage {
        matching: &'static crate::DamageMatch,
        rewrite: crate::Rewrite,
        duration: Duration,
    },
    /// A lasting replacement of moves or counters (see CR 614.1a): `build::replace_until`.
    ReplaceUntil {
        replacement: &'static crate::Replacement,
        duration: Duration,
    },
    /// "[Objects] gain [keyword] until end of turn. The [keyword] cost is equal to its mana
    /// cost." Its rules are on the docs of `build::gain_flashback` and `build::gain_harmonize`.
    GainGraveyardCast {
        objects: Objects,
        keyword: GraveyardKeyword,
    },
    /// "[Cards] gain [ability] until end of turn", of cards that aren't permanents.
    GrantCardAbility(super::CardGrant),
    /// "[Player] may cast [cards] [duration]" on `terms`, as `build::permit_cast` explains.
    PermitCast {
        player: Players,
        cards: Objects,
        duration: Duration,
        terms: CastTerms,
    },
    /// `PermitCast` with "You may cast [`free_for`] spells this way without paying their mana
    /// costs", as `build::permit_play_free_for` explains.
    PermitCastFreeFor {
        player: Players,
        cards: Objects,
        duration: Duration,
        terms: &'static CastTerms,
        free_for: &'static crate::Filter,
    },
    /// "[Player] may cast [card]" on `terms` as this resolves: see `build::may_cast_free`.
    MayCast {
        player: Players,
        card: Objects,
        terms: &'static CastTerms,
        free_below: Option<Amount>,
        copy: bool,
        face: CastFace,
        within_x: bool,
        any_number: bool,
        /// What is paid rather than the mana cost; `terms.free` is then false.
        instead: Option<crate::CastSubstitute>,
    },
    /// "You may cast up to [max] spells from among [cards]" (`build::may_cast_up_to_free`).
    MayCastUpTo {
        player: Players,
        cards: Objects,
        terms: &'static CastTerms,
        max: u8,
    },
    /// "[Player] untaps up to [count] [permanents]" ([`super::build::untap_up_to`]).
    UntapUpTo {
        player: Players,
        count: Amount,
        permanents: Objects,
    },
    /// "[When], [effect]", said in an effect: a delayed triggered ability (`build::delay`).
    Delay {
        ability: AbilityIx,
        carrying: Option<Amount>,
        object: Option<Objects>,
    },
    /// "Until [duration], whenever [event], [effect]": a delayed triggered ability with a
    /// stated duration. Its rules, and what `player` says, are on the docs of
    /// `build::grant_trigger` and `build::grant_trigger_about`.
    GrantTrigger {
        ability: AbilityIx,
        player: Option<Players>,
    },
    /// "When [condition], [effect]", said in the middle of an effect: a reflexive triggered
    /// ability, which reads `object` as [`Objects::Carried`]. See `build::reflexive`.
    Reflexive {
        condition: Option<Condition>,
        ability: AbilityIx,
        carrying: Option<&'static Amount>,
        object: Option<&'static Objects>,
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
    /// "You control [player] during [span]" ([CR 724.1](https://yawgatog.com/resources/magic-rules/#R7241)):
    /// "Some cards allow a player to control another player during that player's next turn."
    ControlPlayer(Players, super::ControlSpan),
    /// "[Player] takes an extra turn after this one" (CR 500.7). Add extra turns in
    /// APNAP order, newest first. May create an ability that triggers only in that turn.
    ExtraTurn(Players, Option<AbilityIx>),
    /// "That player gets an additional [step] after this step": a step added to the active
    /// player's current phase (see [CR 500.9](https://yawgatog.com/resources/magic-rules/#R5009)).
    AdditionalStep(crate::TurnStep),
    /// "You get [amount] additional [step]s after this phase" (`build::additional_step_phases`).
    AdditionalStepPhases(crate::TurnStep, &'static Amount),
    /// Adds these phases, in order, immediately after the current phase if it matches `after`
    /// (see CR 500.8), also in another player's turn. `only` restricts attacking in the first of
    /// them, a combat phase: "Only land creatures can attack during that combat phase."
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
    /// Restarts the game and keeps the linked cards that pass the filter in exile, which the
    /// controller puts onto the battlefield after mulligans (see CR 728.4 and CR 728.5).
    RestartGame { filter: Filter },
    /// "Reveal a [filter] card you own from outside the game" into your hand (see CR 400.11b).
    Wish { filter: Filter },
    /// Makes the selected permanents prepared or unprepared (see CR 723.3a–b).
    SetPrepared { objects: Objects, prepared: bool },
    /// The owners of the named cards discard them if they are still in their hands
    /// ([CR 701.9a](https://yawgatog.com/resources/magic-rules/#R7019a)): "To discard a card,
    /// move it from its owner's hand to that player's graveyard."
    DiscardCards(Objects),
    /// "[Player] may discard up to [count] cards", of that player's choice (see CR 701.9b).
    /// `Amount::Fixed(u8::MAX)` is "any number".
    DiscardUpTo { player: Players, count: Amount },
    /// "[Player] gets [count] [kind] counters", including "you get {E}".
    AddPlayerCounters {
        player: Players,
        kind: CounterKind,
        count: Amount,
    },
    /// "[Player] may pay any amount of [kind]", from 0 to all they have (see CR 107.1c). The next
    /// reads the number paid as [`Amount::ThatMany`]. Paying more than 0 sets [`Condition::Did`].
    MayPayAnyCounters { player: Players, kind: CounterKind },
    /// "[Player] may pay any amount of life" ([`super::build::may_pay_any_life`]).
    MayPayAnyLife { player: Players },
    /// "[Player] may pay [cost] up to [most] times" ([`super::build::may_pay_up_to`]).
    MayPayUpTo {
        player: Players,
        cost: crate::ManaCost,
        most: u8,
    },
    /// "[Player] may pay [cost]" as it resolves ([`super::build::may_pay`]).
    MayPay { player: Players, cost: Cost },
    /// "[Player] discards [count] cards at random" (see CR 701.9b).
    DiscardAtRandom { player: Players, count: Amount },
    /// "[Player] shuffles their library" (see CR 701.24a).
    Shuffle { player: Players },
    /// "[Player] adds [amount] mana in any combination of [colors]", chosen on resolution
    /// ([CR 608.2d](https://yawgatog.com/resources/magic-rules/#R6082d)): "the player announces
    /// these while applying the effect." All five colors is "in any combination of colors".
    AddManaInAnyCombination {
        player: Players,
        amount: Amount,
        colors: crate::Colors,
    },
    /// Records this ability's use for the turn if the preceding instruction did anything.
    MarkAbilityUsed,
    /// Adds [amount] mana of one color chosen on resolution (CR 608.2d), on [`OneColorTerms`].
    AddManaOfOneColor {
        player: Players,
        amount: Amount,
        terms: super::OneColorTerms,
    },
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
    /// "[Permanents] don't untap during their controller's next untap step" (see CR 502.3): a
    /// mark on each, read and cleared in the untap step of whoever controls it then. Sleep.
    SkipNextUntap(Objects),
    /// An instruction a keyword or predefined token type defines, by reference to save room.
    Keyword(&'static super::KeywordEffect),
    /// "Proliferate" (see CR 701.34a): one more of each kind of counter on each one chosen.
    Proliferate,
    /// An instruction about a spell or ability on the stack ([`super::StackEffect`]).
    OnStack(super::StackEffect),
    /// "[First] fights [second]" ([`super::build::fight`]): Prey Upon and Kraul Harpooner.
    Fight(Objects, Objects),
    /// "Adapt N" (see CR 701.46a): N +1/+1 counters if it has none.
    Adapt(u8),
    /// "Unattach [objects]" (see CR 701.3d): each becomes attached to nothing. Lion Sash.
    Unattach(Objects),
    /// "It becomes night", "it becomes day" (see CR 732.2). The Celestus and Brimstone Vandal.
    ItBecomes(super::TimeOfDay),
    /// "[Player's] speed increases by [n]", or with a negative `by` is reduced (see CR 702.179).
    ChangeSpeed { player: Players, by: i8 },
    /// "The Ring tempts [players]" (see CR 701.54a): Enraged Huorn and Call of the Ring.
    RingTempts(Players),
    /// "Roll a d[sides]." and its results table, one ability (see CR 706): [`super::dice`].
    RollDie(super::Roll),
    /// "[Player] creates [count] X/X [token] tokens, where X is [size]" ([`super::SizedTokens`]).
    CreateSizedTokens(&'static super::SizedTokens),
    /// "Create a [token], then put [n] [kind] counters on it" ([`super::CounteredTokens`]).
    CreateTokensWithCounters(&'static super::CounteredTokens),
    /// "Manifest" or "cloak" cards ([`super::face_down::Manifest`]; see CR 701.40, CR 701.58).
    Manifest(super::face_down::Manifest),
    /// "Add [mana]. Until [end of turn or end of combat], you don't lose this mana as steps and
    /// phases end", an exception to mana pools emptying (see CR 106.4). `until` is
    /// `Duration::EndOfCombat` (firebending) or `Duration::EndOfTurn` (see CR 514.2).
    AddManaKept {
        player: Players,
        color: ManaColor,
        amount: Amount,
        until: crate::Duration,
    },
    /// `AddManaKept` until `Duration::EndOfTurn` of mana that may be spent only as `spent_only`
    /// says (see CR 106.6): `build::add_mana_kept_restricted`.
    AddManaKeptRestricted {
        player: Players,
        color: ManaColor,
        amount: Amount,
        until: crate::Duration,
        spent_only: &'static crate::ManaRestriction,
    },
    /// "If [objects] would die this turn, exile [them] instead", or "would leave the battlefield":
    /// its rules are on the docs of [`Departure`].
    ExiledInstead { objects: Objects, of: Departure },
}
