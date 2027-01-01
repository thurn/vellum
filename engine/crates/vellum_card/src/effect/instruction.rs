//! The [`Effect`] enum: every instruction a spell or ability can give as it resolves.
use crate::{
    AbilityIx, Amount, CardDef, CastFace, CastTerms, ChosenKind, Condition, Cost, CounterKind,
    Departure, Duration, ExceptIx, ExileMatch, Filter, Found, GraveyardKeyword, LibraryPosition,
    LibraryRest, Modification, Objects, PickLimit, Players, Prompt, PutOnto, Recipients,
    Regeneration, Revealed, RuleChange, Stop, Taken, Types, Zone,
};
/// Resolution instructions (CR 609.1), carried out as far as possible (CR 609.3).
#[derive(Clone, Copy, Debug)]
pub enum Effect {
    /// CR 608.2c: "The controller of the spell or ability follows its instructions in the order written."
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
    /// Ask only if able (CR 118.3). Apply the effect unless the player pays (CR 118.12a).
    Unless {
        effect: &'static Effect,
        player: Players,
        cost: Cost,
    },
    /// [`Effect::Unless`] asked of each of `players` in turn (`build::unless_any`).
    UnlessAny {
        effect: &'static Effect,
        players: Players,
        cost: Cost,
    },
    /// "Each [player] may [pay `cost`]" for [`Players::Unpaid`] (`build::each_may_pay`).
    EachMayPay {
        players: Players,
        cost: Cost,
        then_unpaid: &'static Effect,
    },
    /// Cumulative upkeep's effect, with its ability's cost ([`crate::Ability::cumulative_upkeep`]).
    CumulativeUpkeep,
    /// `accept` for the first of `players` to agree, as [`Players::ThatPlayer`], else `decline`.
    FirstWilling(Players, &'static Effect, &'static Effect),
    /// Asks `players` in turn to pay `cost` (life alone): `paid` once one does, else `unpaid`.
    FirstToPay {
        players: Players,
        cost: Cost,
        paid: &'static Effect,
        unpaid: &'static Effect,
    },
    /// "Each [player] [effect]": within it [`Players::ThatPlayer`] is the player it is done for, in
    /// turn order from the active player (CR 101.4), or with `starting_with_you` from you.
    ForEachPlayer {
        players: Players,
        starting_with_you: bool,
        effect: &'static Effect,
    },
    /// "For each of those cards, [effect]": once per [`Objects::Each`] of `objects` as first read.
    ForEachObject {
        objects: Objects,
        effect: &'static Effect,
    },
    /// "Choose any number of target players or planeswalkers. For each of them, [effect]"
    /// (`build::for_each_target`): `effect` once for each target of `spec` still legal, those
    /// of the active player first and then in turn order, a permanent with its controller.
    /// Within it [`Objects::Target`] and [`Players::Target`] of `spec` name that one target.
    ForEachTarget {
        spec: crate::SpecIx,
        effect: &'static Effect,
    },
    /// "For each color, ... of that color" ([`super::build::for_each_color`]).
    ForEachColor(&'static Effect),
    /// [`super::build::with_saved_count`].
    WithSavedCount(&'static Amount, &'static Effect),
    /// "[Do this] or [do that]", chosen as it resolves ([`super::build::one_of`]).
    OneOf(&'static [Effect]),
    /// `body` once, then again while [`Stop`] allows ("may repeat" or "if ..., repeat").
    Repeat {
        player: Players,
        body: &'static Effect,
        stop: Stop,
    },
    /// "[Player] chooses one of [objects]" (CR 608.2d), then [`Objects::Those`]; `optional` is "you
    /// may". With none, no one is asked ([CR 609.3](https://yawgatog.com/resources/magic-rules/#R6093)).
    Choose {
        player: Players,
        among: Objects,
        prompt: Prompt,
        optional: bool,
        hidden: bool,
    },
    /// "[Player] searches [zones] for [count] cards": `count` of `among`, or fewer as [`PickLimit`]
    /// allows, then [`Objects::Those`]. A hidden zone's cards aren't revealed (CR 701.23e).
    ChooseCards {
        player: Players,
        among: Objects,
        count: Amount,
        limit: PickLimit,
        prompt: Prompt,
    },
    /// "[Player] chooses a [kind]" as the instruction is reached
    /// ([CR 608.2d](https://yawgatog.com/resources/magic-rules/#R6082d)), kept for "the chosen
    /// name": the name of a card of the game or "another card"
    /// ([CR 201.4](https://yawgatog.com/resources/magic-rules/#R2014)). Every player learns it.
    /// Its `among` restricts names to those of cards it accepts as printed and "another card"
    /// ("a nonland card name"), or restricts card types ("artifact or land").
    ChooseValue {
        player: Players,
        kind: ChosenKind,
        among: Option<&'static Filter>,
    },
    /// "Secretly choose Human, Merfolk, or Goblin" and "for each player, up to one ...".
    Choice(super::ChoiceEffect),
    /// One of `[objects]` at random, then [`Objects::Those`] (see CR 609.3).
    ChooseAtRandom(Objects),
    /// [`super::build::choose_random_up_to`].
    ChooseRandomUpTo { among: Objects, count: Amount },
    /// Makes [`Objects`] the source's "last chosen card" ([`crate::LentFrom::LastChosen`]).
    ChooseFor(Objects),
    /// "[Player] looks at [cards]", cards of a hidden zone ([`super::build::look_at`]).
    LookAt { player: Players, cards: Objects },
    /// "Counter [spell]" ([CR 701.6a](https://yawgatog.com/resources/magic-rules/#R7016a)): "To
    /// counter a spell or ability means to cancel it, removing it from the stack. It doesn't
    /// resolve and none of its effects occur. A countered spell is put into its owner's graveyard."
    Counter(Objects),
    /// "Counter [spell]. If that spell is countered this way, [put it into a zone] instead" (see
    /// CR 608.2c): exile or the top of its owner's library ([`crate::Malformed::Countered`]).
    CounterInto { spells: Objects, zone: Zone },
    /// "Copy [spells][ [count] times][, except ...]" (`build::copy_spell_except`). `controller` puts
    /// the copies on the stack: you, or demonstrate's opponent (`build::copy_spell_for`).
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
    /// "Regenerate [permanents]" (see CR 701.19a, quoted on `build::regenerate`).
    Regenerate(Objects),
    /// "Regenerate [permanents]", and what follows as this shield is used ([`super::RegenerateThen`]).
    RegenerateThen(super::RegenerateThen),
    /// "All damage already dealt to [permanents] is healed" (`build::remove_all_damage`).
    RemoveAllDamage(Objects),
    /// "Tap [permanents]" ([CR 701.26a](https://yawgatog.com/resources/magic-rules/#R70126a)).
    Tap(Objects),
    /// "[Permanents] phase out". Its rules are on the docs of `build::phase_out`.
    PhaseOut(Objects),
    /// "[Permanents] phase out until this leaves the battlefield" (`build::phase_out_until_this_leaves`).
    /// With `tapped`, "tap [them] as [they phase] in this way"
    /// (`build::phase_out_until_this_leaves_tapped`).
    PhaseOutUntilThisLeaves { objects: Objects, tapped: bool },
    /// "Untap [permanents]" (CR 701.26b).
    Untap(Objects),
    /// "Exile [objects]" (see CR 701.13a, quoted on `build::exile`).
    Exile(Objects),
    /// "Exile from the top until [a matching card]", then `when_found` ([`ExileMatch`]).
    ExileUntil {
        player: Players,
        matching: ExileMatch,
        when_found: &'static Effect,
    },
    /// [`super::build::discover`], [`super::build::discover_then`]: "discovers [value]".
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
    /// "[Players] sacrifices [count] [permanents]" (`build::sacrifice_chosen`), a count each.
    SacrificeChosen {
        player: Players,
        filter: Filter,
        count: Amount,
        /// For a nonempty set of types, each permanent satisfies one distinct type.
        distinct_types: Types,
        /// "Another": the source can't be the first `AnyOf` choice, or any of another filter.
        other: bool,
    },
    /// "Return [objects] to their owners' hands" (see CR 400.3).
    ReturnToHand(Objects),
    /// "Put [objects] into their owners' graveyards" (CR 400.3), from wherever they are, by no
    /// keyword action: one put there from exile was not destroyed, sacrificed, milled or discarded.
    PutIntoGraveyard(Objects),
    /// "Return [cards] to the battlefield" ([`super::build::return_to_battlefield`]).
    ReturnToBattlefield(Objects),
    /// [`PutOnto`]: [`super::build::put_onto_battlefield`].
    PutOntoBattlefield(&'static PutOnto),
    /// "... attached to [a host]" its controller chooses for each: [`super::build::put_onto_attached`].
    PutOntoAttached {
        put: &'static PutOnto,
        host: &'static Filter,
    },
    /// [`super::build::put_onto_attached_to_player`]: [cards] attached to [a player].
    PutOntoAttachedToPlayer { cards: Objects, player: Players },
    /// "Return [cards] to the battlefield transformed": [`super::build::return_transformed`].
    ReturnTransformed {
        cards: Objects,
        tapped: bool,
        under: Option<Players>,
        counters: Option<(CounterKind, u8)>,
    },
    /// "... attached to [a host]" it names: [`super::build::return_transformed_attached`].
    ReturnTransformedAttached(super::TransformedAttached),
    /// Turns a transforming permanent to its other face in place (CR 701.27a).
    Transform(Objects),
    /// "Exile them, then meld them into [result]": this and one permanent `filter` accepts with the
    /// other meld card's name, both owned and controlled by its controller, enter melded with the
    /// combined back face up (see CR 701.42a, CR 701.42c; [`crate::definition::Shape::Meld`]).
    Meld(Filter),
    /// [`Effect::Meld`] that "enters tapped and attacking" (see CR 508.4).
    MeldAttacking(Filter),
    /// Changes a permanent's status to flipped (CR 710.4).
    Flip(Objects),
    /// The attackers become blocked even if no creature blocks them.
    BecomeBlocked(Objects),
    /// Return the cards to the battlefield flipped under their owners’ control.
    ReturnFlipped(Objects),
    /// Return the cards to the battlefield under their owners' control, with lands entering tapped.
    ReturnWithLandsTapped(Objects),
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
    /// "[Player] puts [count] cards from their hand on top of their library" (CR 609.3, 401.4).
    PutBack { player: Players, count: Amount },
    /// The player chooses any number of hand cards and their order on the library bottom (see
    /// [CR 401.4](https://yawgatog.com/resources/magic-rules/#R4014)). The outcome is the cards.
    PutAnyOnBottom { player: Players },
    /// "[Player] shuffles [cards] into their library" (CR 400.3, CR 701.24a, CR 701.24d).
    ShuffleInto { player: Players, cards: Objects },
    /// Shuffle the sets into their owners' libraries together and remember each owner's count.
    ShuffleTogether { players: Players, cards: Objects },
    /// "[Player] looks at the top [look] cards of their library", takes what [`Taken`] says, puts
    /// `top` of them (with `top_optional`, up to `top`) back on top and the rest where
    /// [`LibraryRest`] names (see CR 401.2). `library` is another player's, if it is given.
    Dig {
        player: Players,
        library: Option<&'static Players>,
        look: Amount,
        take: Taken,
        top: u8,
        top_optional: bool,
        rest: LibraryRest,
    },
    /// "[Player] looks at the top [count] cards of [library]'s library, then puts any number on the
    /// bottom and the rest on top", in any order. With [`Players::EachOpponent`] it is "fateseal
    /// [count]" (see CR 701.29a): the player chooses one opponent of the effect's controller.
    Fateseal {
        player: Players,
        library: Players,
        count: Amount,
    },
    /// "[Player] searches their library for [count] [filter] cards"; see `build::search`.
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
    /// "[Player] draws [count] cards", one at a time (CR 121.1, CR 121.2).
    Draw { player: Players, count: Amount },
    /// "[Player] draws up to [max] cards": each chooses how many, then draws them (`draw_up_to`).
    DrawUpTo { player: Players, max: u8 },
    /// "[Player] discards [count] cards" (see CR 701.9b). Several players all choose before any card
    /// moves (see CR 101.4). Each of a group is "that player" in its count ([`Players::is_each`]).
    Discard { player: Players, count: Amount },
    /// "[Player] mills [count] cards", from the top of their library (see CR 701.17a).
    Mill { player: Players, count: Amount },
    /// "[Player] scries [count]" (CR 701.22a).
    Scry { player: Players, count: Amount },
    /// "[Player] surveils [count]" (CR 701.25a).
    Surveil { player: Players, count: Amount },
    /// "[Permanents] explore" (see CR 701.44a).
    Explore(Objects),
    /// "[Player] manifests dread" (CR 701.62a).
    ManifestDread(Players),
    /// "[Player] amasses [subtype] [count]" (CR 701.47a, CR 701.47c); names the Army as [`Objects::Those`].
    Amass {
        player: Players,
        army: crate::Army,
        count: Amount,
    },
    /// "Airbend [objects]" (CR 701.65a); owner may cast exiled card for {2} ([`CastTerms::AIRBENT`]).
    Airbend(Objects),
    /// "Assimilate [objects]" (CR 701.72a, CR 701.72b): they are yours, each with a +1/+1 counter
    /// and a Borg artifact creature ([`super::ASSIMILATED`]). Names them as [`Objects::Those`].
    Assimilate(Objects),
    /// "Earthbend [count]" of the land `target` (CR 701.66a), [`crate::EARTHBEND_RETURN`] included.
    Earthbend { target: Objects, count: Amount },
    /// "[Player] flips a coin" and calls it (CR 705.2). [`Condition::WonFlip`] reads the flip.
    FlipCoin(Players),
    /// Play a subgame; [`Players::SubgameNonwinners`] names nonwinners (see CR 730.1a).
    Subgame,
    /// The spell or ability's source deals this much to each recipient (see CR 120.2b).
    DealDamage { to: Recipients, amount: Amount },
    /// Other ways to deal damage, and preventing it ([`super::DamageInstruction`]).
    Damage(super::DamageInstruction),
    /// "[Player] gains [amount] life". Its rules are on the docs of `build::gain_life`.
    GainLife { player: Players, amount: Amount },
    /// Note the player's life total for the source (see CR 607.2).
    NoteLifeTotal(Players),
    /// Record the chosen player on the source for later linked-player abilities (CR 607.2).
    LinkPlayer(Players),
    /// Record the value this resolution chose on the source, for its linked abilities that read it
    /// (CR 607.2). A source that has left keeps only a card name, for its abilities on the stack.
    LinkChosen,
    /// Run the inner effect with `Players::ThatPlayer` bound to the source's linked player.
    ForLinkedPlayer(&'static Effect),
    /// "Each player returns [their own cards]": carries out the inner effect with each owner
    /// putting their own cards onto the battlefield, so none is counted as put there by the
    /// player whose spell or ability this is. The cards still move as the inner effect says, at
    /// once. Without it, one player performs the instruction for everyone ("return all creature
    /// cards from all graveyards to the battlefield under their owners' control").
    OwnersPut(&'static Effect),
    /// Record the life lost in this event on the source for [`Effect::GainLinkedLife`].
    NoteLifeLost,
    /// Controller gains life equal to the life loss noted on the source.
    GainLinkedLife,
    /// "[Player] loses [amount] life" (CR 119.3).
    LoseLife { player: Players, amount: Amount },
    /// "For each [times], each [player] loses [life] life unless that player [pays `cost`]".
    LoseLifeUnlessEach {
        players: Players,
        times: &'static Amount,
        life: u8,
        cost: Cost,
    },
    /// "[Player]'s life total becomes [amount]". Its rules are on the docs of `build::set_life`.
    SetLife { player: Players, to: Amount },
    /// [Create tokens](super::build::create_tokens_arriving).
    CreateTokens {
        player: Players,
        token: &'static CardDef,
        count: Amount,
        arrival: super::Arrival,
    },
    /// Create several kinds of token in one event.
    CreateTokensTogether(Players, &'static [(&'static CardDef, u8)]),
    /// "Create [count] [first] and [count] [second] tokens" at once (`build::create_tokens_of_each`).
    CreateTokensOfEach {
        player: Players,
        tokens: &'static [&'static CardDef],
        count: Amount,
    },
    /// Create token copies as [`super::build::create_copies_arriving`] specifies.
    CreateCopies {
        player: Players,
        of: Objects,
        count: Amount,
        /// Own-face [exceptions](crate::Face::excepts), or none for an exact copy.
        except: Option<ExceptIx>,
        arrival: &'static super::Arrival,
    },
    /// "[Objects] become a copy of [of]" (`build::become_copy`, `become_copy_except`).
    BecomeCopy {
        objects: Objects,
        of: Objects,
        except: Option<ExceptIx>,
        duration: Duration,
    },
    /// A creature spell cast for [`crate::CastingOption::Mutate`] merges with its target (see CR 702.140c).
    Mutate(Objects),
    /// Counters put, moved, removed or doubled ([`super::CounterEffect`]).
    Counters(super::CounterEffect),
    /// "Put [count] [kind] counters on [objects]" ([`super::build::add_counters`]).
    AddCounters {
        objects: Objects,
        kind: CounterKind,
        count: Amount,
    },
    /// Put +1/+1 counters on a source that isn't monstrous and make it monstrous (CR 701.37a).
    Monstrosity(Amount),
    /// Mana a spell or ability adds to a player’s mana pool.
    Mana(super::ManaGain),
    /// "[Objects] gain your choice of [keyword] or [keyword] [duration]": [`super::ByChoice`].
    ModifyByChoice(super::ByChoice),
    /// "[Objects] get, gain or become [modifications] [duration]" (see `build::modify`).
    Modify {
        objects: Objects,
        modifications: &'static [Modification],
        duration: Duration,
    },
    /// "Change the text of [objects] by replacing [words] [duration]" (`build::change_text`).
    ChangeText {
        objects: Objects,
        words: crate::TextWords,
        duration: Duration,
    },
    /// "Exchange control of [first] and [second]". See `build::exchange_control`.
    ExchangeControl(Objects, Objects),
    /// "If both are still legal, that player sacrifices the first and returns the second to the
    /// battlefield at the same time": nothing happens unless the permanent is still there and the
    /// card is still in a graveyard. Goblin Welder.
    SacrificeAndReturn {
        sacrifice: Objects,
        give_back: Objects,
    },
    /// "Exchange both objects' current rules text for this duration" (`build::exchange_rules_text`).
    ExchangeRulesText(Objects, Objects, Duration),
    /// "Exchange life totals with [player]". Its rules are on the docs of `build::exchange_life`.
    ExchangeLife { with: Players },
    /// "Exchange [player]'s life total with [object]'s power" (`build::exchange_life_and_power`).
    ExchangeLifeAndPower { player: Players, object: Objects },
    /// "Exchange [player]'s life total with [object]'s toughness", as above.
    ExchangeLifeAndToughness { player: Players, object: Objects },
    /// Have the two players named by `Players` exchange life totals (see CR 701.12c).
    ExchangeLifeBetween(Players),
    /// "Attach [objects] to [host]" (see CR 701.3a), as equip does ([`crate::Ability::equip`]).
    Attach { objects: Objects, to: Objects },
    /// "Move this Aura to that legal player" (see CR 701.3a): [`super::build::attach_to_player`].
    AttachToPlayer { aura: Objects, player: Players },
    /// "Attach this to [a planeswalker] as though it were a creature" (see CR 702.6e).
    EquipPlaneswalker(Objects),
    /// "[Rule change] [duration]": a resolving spell or ability changes a rule of the game for
    /// the players it names (see CR 613.11). Each change is numbered when the game loads the
    /// ability ([`crate::Ability::try_for_each_rule`]).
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
    /// A lasting change of damage (see CR 614.1a): its definition check has the rules.
    ReplaceDamage {
        matching: &'static crate::DamageMatch,
        rewrite: crate::Rewrite,
        duration: Duration,
    },
    /// A lasting replacement of moves, counters or tokens (see CR 614.1a): `build::replace_until`.
    ReplaceUntil {
        replacement: &'static crate::Replacement,
        duration: Duration,
    },
    /// A replacement of a player's next draw this turn, or each: `build::replace_draws_until`.
    ReplaceNextDraw {
        player: Players,
        instead: &'static Effect,
        lasting: Option<Duration>,
    },
    /// "[Objects] gain flashback or harmonize": `build::gain_flashback`, `build::gain_harmonize`.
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
    /// `PermitCast`, casting `free_for` spells for free (`build::permit_play_free_for`).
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
        max: super::CastBudget,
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
        player: Option<Players>,
    },
    /// "Until [duration], whenever [event], [effect]"; `build::grant_trigger` says its rules.
    GrantTrigger {
        ability: AbilityIx,
        player: Option<Players>,
    },
    /// A reflexive "when [condition], [effect]", with `object` as [`Objects::Carried`].
    Reflexive {
        condition: Option<Condition>,
        ability: AbilityIx,
        carrying: Option<&'static Amount>,
        object: Option<&'static Objects>,
    },
    /// "[Player] gets an emblem with [abilities]" (see CR 114.2, quoted on `build::get_emblem`).
    GetEmblem {
        player: Players,
        emblem: &'static CardDef,
    },
    /// "[Player] becomes the monarch" or "takes the initiative" ([`crate::PlayerDesignation`]).
    TakeDesignation {
        player: Players,
        designation: crate::PlayerDesignation,
    },
    /// "[Player] ventures into Undercity", the initiative's.
    VentureIntoUndercity { player: Players },
    /// The player ventures into the dungeon (CR 701.49a–c).
    Venture { player: Players },
    /// Turns, player control and the end of the game ([`super::TurnEffect`]).
    Turn(super::TurnEffect),
    /// "Reveal a [filter] card you own from outside the game" into your hand (see CR 400.11b).
    Wish { filter: Filter },
    /// Makes the selected permanents prepared or unprepared (see CR 723.3a–b).
    SetPrepared { objects: Objects, prepared: bool },
    /// The owners of the named cards discard them if still in their hands (see CR 701.9a).
    DiscardCards(Objects),
    /// "[Player] may discard up to [count] cards" (see CR 701.9b); `Fixed(u8::MAX)` is any number.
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
    /// "[Player] may pay [cost] any number of times" ([`super::build::may_pay_any_times`]).
    MayPayAnyTimes { player: Players, cost: Cost },
    /// "[Player] may pay [cost]" as it resolves ([`super::build::may_pay`]).
    MayPay { player: Players, cost: Cost },
    /// "You may pay {X}. ... X can't be greater than [max]" ([`super::build::may_pay_x_at_most`]).
    MayPayBoundedX {
        player: Players,
        cost: crate::ManaCost,
        max: &'static Amount,
    },
    /// "[Player] discards [count] cards at random" (see CR 701.9b).
    DiscardAtRandom { player: Players, count: Amount },
    /// "Discard any number of cards at random" (see CR 701.9b); [`Amount::ThatMany`] counts them.
    DiscardAnyNumberAtRandom { player: Players },
    /// "[Player] shuffles their library" (see CR 701.24a).
    Shuffle { player: Players },
    /// Records this ability's use for the turn if the preceding instruction did anything.
    MarkAbilityUsed,
    /// Choose permanents to keep and sacrifice or destroy the rest.
    Keep(super::KeepEffect),
    /// "[Permanents] don't untap during their next untap step" ([`super::build::skip_next_untap`]).
    SkipNextUntap(Objects),
    /// "Simultaneously untap all tapped [creatures] and tap all untapped [creatures]".
    SwapTapped(Objects),
    /// An instruction a keyword or predefined token type defines, by reference to save room.
    Keyword(&'static super::KeywordEffect),
    /// "Proliferate" (see CR 701.34a): one more of each kind of counter on each one chosen.
    Proliferate,
    /// An instruction about a spell or ability on the stack ([`super::StackEffect`]).
    OnStack(super::StackEffect),
    /// "[First] fights [second]" ([`super::build::fight`]): Prey Upon and Kraul Harpooner.
    Fight(Objects, Objects),
    /// "Each deals damage equal to its [stat] to the other" (`build::mutual_damage`): no fight.
    MutualDamage {
        first: Objects,
        second: Objects,
        stat: crate::Stat,
    },
    /// "Adapt N" (see CR 701.46a): N +1/+1 counters if it has none.
    Adapt(u8),
    /// "Unattach [objects]" (see CR 701.3d): each becomes attached to nothing. Lion Sash.
    Unattach(Objects),
    /// "Attach [aura] to another permanent it can enchant" (see CR 701.3a). Aura Graft.
    ReattachAura { aura: Objects },
    /// [`super::build::reattach_each_to_chosen_opponent`]: each Aura to a chosen opponent.
    ReattachEachToChosenOpponent(Objects),
    /// "It becomes night", "it becomes day" (see CR 732.2). The Celestus and Brimstone Vandal.
    ItBecomes(super::TimeOfDay),
    /// "[Player's] speed increases by [n]", or with a negative `by` is reduced (see CR 702.179).
    ChangeSpeed { player: Players, by: i8 },
    /// "The Ring tempts [players]" (see CR 701.54a): Enraged Huorn and Call of the Ring.
    RingTempts(Players),
    /// "Roll a d[sides]." and its results table, one ability (see CR 706): [`super::dice`].
    RollDie(super::Roll),
    /// "Roll again" inside a [`super::DieResult`] row (see CR 706.3c): Delina, Wild Mage.
    RollAgain,
    /// "[Player] creates [count] X/X [token] tokens, where X is [size]" ([`super::SizedTokens`]).
    CreateSizedTokens(&'static super::SizedTokens),
    /// Cards or tokens brought somewhere in steps of their own ([`super::Bring`]).
    Bring(super::Bring),
    /// "Create a [token], then put [n] [kind] counters on it" ([`super::CounteredTokens`]).
    CreateTokensWithCounters(&'static super::CounteredTokens),
    /// "Create a [token] that's blocking [an attacker]" ([`super::BlockingTokens`]).
    CreateTokensBlocking(super::BlockingTokens),
    /// "Create [amount] [token] tokens attached to `[attached_to]`" (CR 303.4i, CR 701.7a).
    CreateTokensAttachedToPlayer {
        controller: Players,
        token: &'static CardDef,
        amount: Amount,
        attached_to: Players,
    },
    /// "Manifest" or "cloak" cards ([`super::face_down::Manifest`]; see CR 701.40, CR 701.58).
    Manifest(super::face_down::Manifest),
    /// Two zones' cards change places ([`super::ExchangeZones`]).
    ExchangeZones(super::ExchangeZones),
    /// Exile the objects instead of dying or leaving, for the duration in [`Departure`].
    ExiledInstead { objects: Objects, of: Departure },
    /// Flip the source onto the battlefield and apply an effect to what it touches.
    Throw(&'static super::Throw),
}
