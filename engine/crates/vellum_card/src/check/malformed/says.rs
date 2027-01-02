//! What a build failure says of each [`Malformed`] definition.

use super::Malformed;

impl Malformed {
    /// What is wrong and what to change in the card file, as the build failure says it. A
    /// card writer reads it with the card file open, so it names the builder, the entry or
    /// the field to change.
    pub const fn says(self) -> &'static str {
        match self {
            Malformed::Flanking => {
                "a face with flanking has both halves: add `Keywords::FLANKING` to `.keywords(...)` and `Ability::flanking()` to `.abilities(...)`, or neither"
            }
            Malformed::FlankingGrant => {
                "a grant of flanking has both halves: list `Modification::AddKeywords(Keywords::FLANKING)` beside a `Modification::grant(n)` of an `Ability::flanking()` in the face's `.grants(...)`, or neither"
            }
            Malformed::GivenEvoke => {
                "a rule that gives spells evoke gives the permanents they become the trigger too: list `Ability::evoke()` in the face's `.grants(...)`, for \"you\", from a hand, a library or exile, at a cost with no {X}"
            }
            Malformed::GivenBlitz => {
                "a rule that gives spells blitz gives the permanents they become the trigger too: list `Ability::GIVEN_BLITZ_DRAW` in the face's `.grants(...)`, for \"you\""
            }
            Malformed::DecayedCounter => {
                "a decayed counter gives its creature the whole keyword: list `Ability::decayed(n)` in the face's `.grants(...)`, where `n` is the index of an `Ability::decayed_sacrifice()` in its `.abilities(...)`"
            }
            Malformed::ExaltedCounter => {
                "an exalted counter gives its permanent the ability: list `Ability::exalted()` in the face's `.grants(...)`"
            }
            Malformed::ArrivalCounters => {
                "`counters` of a `PutOnto` or an `Arrival` lists each kind once, and at most `MOST_ARRIVAL_COUNTERS` kinds, and `counters_if` names a card type and goes with `counters`"
            }
            Malformed::PreventionRider => {
                "the `then` of an `DamageInstruction::PreventDamage` names by index an ability of the face written with `Trigger::REFLEXIVE`, and the shield prevents the next damage to you: build it with `prevent_next_damage_then`"
            }
            Malformed::OneOf => {
                "`one_of` takes two or more instructions, and an ability has one of it or one vote"
            }
            Malformed::ForEachColor => {
                "`for_each_color` takes `&sequence(&[choose(.., permanents, Prompt::new(Purpose::ChooseOfColor).most(1)), add_counters(those(), kind, n)])`"
            }
            Malformed::SearchRestriction => {
                "use a library search for a constrained search, with two alternatives and count two for one of each"
            }
            Malformed::ZeroDivisor => "`Amount::DividedBy` requires a positive divisor in `by`",
            Malformed::NoCounters => {
                "the number of counters is one or more: name it, or leave the instruction out"
            }
            Malformed::ShieldFilter => {
                "damage is prevented to whatever the filter accepts later: name the permanents without X, a target or another part of the resolving ability"
            }
            Malformed::ExpectedOneFace => {
                "this card's shape takes exactly one `Face`: remove the extra faces from `card(...)`, or pass the card's printed shape to `card_with_shape`"
            }
            Malformed::ExpectedTwoFaces => {
                "this card's shape takes two faces: list the back face after the front face in `card_with_shape`"
            }
            Malformed::ExpectedFusedFace => {
                "a split card with fuse takes three faces: its two halves, then `Face::fused(...)` for the combined spell"
            }
            Malformed::ExpectedDoors => {
                "a Room has four faces: write `room(&doors(name, &halves(left, right)))`, which adds those with both doors unlocked and with neither"
            }
            Malformed::Doors => {
                "`Trigger::UNLOCKS_THIS_DOOR` is an ability of a half of a Room, about itself (`Subject::This`)"
            }
            Malformed::FaceUse => {
                "the faces are out of order: list the card's generated printed faces front first, then any `Face::prototyped()`, `Face::bestowed()` or `Face::fused(...)` face"
            }
            Malformed::Target => {
                "an `Objects::Target(n)` or `Players::Target(n)` has no matching target: give the ability a `TargetSpec` at index n in `.targeting(...)`, of a player kind for `Players::Target` and an object kind for `Objects::Target`, with `count` at least the number required; an ability target's filter says only whose it is, its source's card types or supertypes, or that its source is colorless or not a commander, and divided damage needs a `TargetSpec` ranging from zero or one to the fixed damage total"
            }
            Malformed::UncountedThatMany => {
                "Amount::ThatMany before any instruction of a triggered ability has run: use Amount::Carried"
            }
            Malformed::ThatPlayer => {
                "`Players::ThatPlayer` names no player here: use it only inside `for_each_player(...)`, in the effect of a replacement of draws or in a trigger whose event names a player (a cast, discard, damage to a player, step, draw or player-attack trigger), and otherwise name the player (`you()`, `Players::Target(n)`, `Players::ControllerOf(...)`)"
            }
            Malformed::Each => {
                "`Objects::Each` names no object here: use it only inside `for_each_object(...)`, and otherwise name the objects (`those()`, `Objects::Target(n)`)"
            }
            Malformed::DefendingPlayer => {
                "`Players::DefendingPlayer` names no player here: use it only in a triggered ability on one creature's attack or block (`Trigger::ATTACKS`, `Trigger::ATTACKS_AND_ISNT_BLOCKED`, `Subject::A(...)` attacking), which records the player that creature attacks, or in the `.only_if(...)` condition of a rule change about this creature's own attack (`Governed::Attack`, `BeBlocked` or `BlockedBy` of `Objects::This`), or in the target filter of an activated ability with `.only_if(&Condition::Is(this(), Filter::Attacking))`, or in the `then` amount of a power or toughness that `Modification::DefinePt` defines as `Amount::If` by `Condition::Is(Objects::This, Filter::Attacking)`, or in a `Modification::ModifyPtBy` of a static ability on `Objects::This` with that condition, or in the `then` amount of an `Amount::If` by `Condition::Is(Objects::AttachedTo, Filter::Attacking)` in a static ability on `Objects::AttachedTo`"
            }
            Malformed::Paid => {
                "`Condition::Paid` (or `Amount::Paid(PaidAmount::TimesKicked)`) asks about a cost the face cannot be cast with, or the face lists more than two `CastingOption::Kicker` entries: add the matching `CastingOption` to the face's `.casting(...)` (two kickers for `CastingKind::SecondKicker`, `CastingOption::Multikicker` for `Amount::Paid(PaidAmount::TimesKicked)`), or remove the condition"
            }
            Malformed::Grant => {
                "`Modification::Grant(ix)` points past the face's `.grants(...)`: add the granted ability to `.grants(...)`, or fix the index"
            }
            Malformed::GrantOthers => {
                "`Modification::GrantOthers` belongs in an `Effect::Modify` of the last of the face's `.abilities(...)`, followed by `.grants_its_others()`, and the abilities and keywords it grants must fit in `MODIFY_PARTS` with the effect's other parts"
            }
            Malformed::MultiplyPt => {
                "`Modification::MultiplyPt` belongs in an `Effect::Modify`, with a `factor` of 2 or 3 and at least one of `power` and `toughness`"
            }
            Malformed::Different => {
                "`TargetSpec::different` takes a quality with one value for each object: `Quality::Name`, `Quality::Power` or `Quality::ManaValue` on a spec that chooses several objects and requires none, `Quality::Power` or `Quality::ManaValue` on `TargetSpec::exactly_x`, or `Quality::Controller` on permanents, either so or as a fixed number of two or more"
            }
            Malformed::ExactlyX => {
                "`TargetSpec::exactly_x` belongs on the own target of a spell, of an activated ability whose cost has {X} or a part paid with X objects or X counters, or of \"When this enters\", not on a mode's or on another triggered ability's, whose X nothing limits to the legal targets"
            }
            Malformed::XFromCost => {
                "`Ability::x_from_cost` belongs on an activated ability with no mana in its cost, or with one {X} in it beside a discard, an exile from your graveyard or the choice of a card in exile (`CostPart::choose_exiled_x`), or on a spell with no {X} and no casting option, with one chosen part (the whole additional cost of a spell), which sacrifices one permanent, or of an activated ability may discard one card, that a filter such as `mana_value_is_x()` compares with X, and a cost with such a part needs it"
            }
            Malformed::PaidTarget => {
                "`TargetSpec::if_paid` and `unless_paid` belong on a spell's own target, one of them at most: put `.only_if(&Condition::Paid(..))` on a triggered ability that asks what was paid"
            }
            Malformed::Lost => {
                "`Modification::LoseAbility(ix)` belongs in a static ability whose `LayerSpec` affects `Objects::This`, and its index must name one of the face's own `.abilities(...)`; `Modification::LoseThisAbility` belongs in an `Effect::Modify` of `Objects::This` by an activated ability"
            }
            Malformed::NameOrControl => {
                "`Modification::SetName` or `Modification::AllNames` belongs in a static ability with no condition whose `LayerSpec` affects `Objects::This` or `Objects::AttachedTo`, `Modification::ControlBy` in an `Effect::Modify`, and `Modification::ControlledByMonarch` in a static ability"
            }
            Malformed::EntryChoice => {
                "`Modification::CopyEntryChoice` belongs in a static ability with no condition whose `LayerSpec` affects `Objects::AttachedTo`"
            }
            Malformed::FullText => {
                "`Modification::FullTextOfGraveyardTop` belongs alone in a static ability with no condition whose `LayerSpec` affects `Objects::This`: its `card` reads only what is printed on a card, and its `with` names a `CopyException` of `CopyChange::Has` alone"
            }
            Malformed::ColorWordsAsChosen => {
                "`Modification::ReadColorWordsAsChosen` belongs alone in a static ability with no condition whose `LayerSpec` affects `permanents(Filter::Any)`: write `Ability::color_words_read_as_chosen()`"
            }
            Malformed::Under => {
                "the controller named by `PutOnto::under` or `return_transformed_under(...)` may be several players: name one player, or wrap the instruction in `for_each_player(...)` and put it under `Players::ThatPlayer`"
            }
            Malformed::NoModification => {
                "a `LayerSpec` or an `Effect::Modify` lists no `Modification`: add what it changes, or remove it"
            }
            Malformed::Parts => {
                "an `Effect::Modify` lists more modifications than `MODIFY_PARTS`: split it into two `Effect::Modify` instructions in a `sequence(...)`"
            }
            Malformed::Copy => {
                "a copy names a `CopyException` past the face's `.excepts(...)`, or a `CopyChange::Has(ix)` names an ability past its `.grants(...)`: add the exception or the ability to the face, or fix the index. A form of `Replacement::enters_as_form` is an exception of a power and toughness, then a subtype if it gains one, then keywords if it has any, and there are two or more forms"
            }
            Malformed::AddMana => {
                "`ManaGain::Choice` and `ManaGain::Product` let the activator choose the kind, which only a mana ability (`Ability::mana`, `Ability::mana_of`) can do: use `add_mana_of_kind` (`ManaGain::OfKind`) for a fixed kind or `ManaGain::OfOneColor` or `ManaGain::InAnyCombination` to ask on resolution"
            }
            Malformed::NewGame => {
                "`TurnEffect::RestartGame` and `Effect::Subgame` belong in a spell or an activated or triggered ability: move them out of the replacement or mana ability"
            }
            Malformed::EndTurn => {
                "`Effect::Turn(TurnEffect::EndTurn)` and `CombatEffect::EndCombatPhase` cannot be in a replacement ability: move it to a spell, or an activated or triggered ability"
            }
            Malformed::Countered => {
                "`Effect::CounterInto` takes only `Zone::Exile`, `Zone::Library` or `Zone::Hand`: file a ticket for any other zone"
            }
            Malformed::Cost => {
                "an `Effect::Unless` or cumulative upkeep cost must be mana alone, life alone, (for `Effect::Unless`) `CostPart::GenericFor(amount)`, `CostPart::PayCounters(kind, n)` or `CostPart::PayCountersFor(kind, amount)` alone, the discard of one card from hand (for `Effect::Unless`, of one or more), the sacrifice of one permanent, or (for `Effect::Unless`) the tapping of one permanent or `CostPart::waterbend(n)` beside n generic mana, or (for `Effect::Unless`) a choice of one sacrifice or an amount of life or `CostPart::sacrifice_total_power(n)`, or (for `Effect::Unless`) a discard of cards at random or one card put from hand on top of the library: file a ticket for any other cost"
            }
            Malformed::UnlessX => {
                "an `Effect::Unless` cost with {X} needs {X} in the mana cost of its spell or the activation cost of its ability, which announces the value"
            }
            Malformed::Dig => {
                "`Effect::Dig` of a library apart from the looker's works only with `Taken::FaceDown` of one or more cards or `Taken::ChooseRevealed`, with `LibraryRest::Bottom(LibraryOrder::Random)` and nothing kept on top (or in any order for your own library), with `Taken::None` and `LibraryRest::Graveyard` keeping one on top, or with `Taken::None`, `LibraryRest::Top` and nothing kept on top; `Taken::ExiledOneOfEachType` puts nothing on top, `Taken::IntoHand` takes no divided amount, and `PutTo::BattlefieldOrHand` works only in a `Taken::Choose` with a count of 1; `Choose::different` takes power or name, with `up_to` and a count over 1, and `PutTo::BattlefieldFaceDown` only in a look"
            }
            Malformed::UntilAnotherExiled => {
                "`Duration::UntilAnotherExiledWithThis` (\"until you exile another card with this creature\") works only with `Effect::PermitCast`"
            }
            Malformed::CounterThreshold => {
                "`TriggerEvent::CounterThreshold` is made by `Trigger::counter_threshold`, of one counter or more, and is never delayed"
            }
            Malformed::SpellCap => {
                "`Governed::SpellCap` caps `Filter::Any` at any limit, spells without a card type (`Filter::Not(&Filter::Types(..))`), or a subtype / negated-subtype filter, each at any limit: file a ticket for any other cap"
            }
            Malformed::BlockedBy => {
                "`BlockedBy::AtLeast` needs two or more blockers and `BlockedBy::AtMost` one or more: for \"can't be blocked\", use `Governed::BeBlocked`"
            }
            Malformed::Rules => {
                "a prohibition on casting or entering from a zone needs valid source zones and `When::Never`"
            }
            Malformed::ModeRange => {
                "`Modal.choose` is `ModeCount::exactly(n)` with 1 <= n <= 5 and no more than the modes (unless `repeat`), or `ModeCount::range(1, n)` of a spell of n <= 5 modes (\"Choose one or both\" or \"Choose one or more\"), or `ModeCount::up_to` of the ability's n <= 5 modes, or `ModeCount::range(0, n)` with n <= 5 and `repeating()` (\"Choose up to n\", any mode again), or `ModeCount::pawprints(n)` with n <= 5, `repeating()` and every mode `Mode::pawprints(1..=n)`: file a ticket for any other count"
            }
            Malformed::ChosenAmong => {
                "`Effect::ChooseValue.among` restricts a card name, or a card type by `Filter::Types` or `Filter::Not` of one, a creature type by `Filter::Not` of one creature type, or a player by `Filter::Whose`: drop it or file a ticket for the missing vocabulary"
            }
            Malformed::SecretChoice => {
                "`ChoiceEffect::ChooseSecretly` chooses one of two or more creature types, and `CostAction::RevealChoice` needs an ability of the same face that chooses one secretly, as `CostAction::RevealChosenOpponent` needs one with `ChoiceEffect::RememberOpponentSecretly` or `Rewrite::ChooseOpponentSecretly`"
            }
            Malformed::TokenChoice => {
                "`ChoiceEffect::CreateOneOf` offers two or more tokens, each with a name of its own"
            }
            Malformed::CopiedNames => {
                "`ChoiceEffect::ChooseUnchosenCardCopy` offers one to eight card names, each once"
            }
            Malformed::TheirNextTurn => {
                "`Duration::EndOfTheirNextTurn` is only for `Effect::PermitCast` to one player, who is \"they\", and for the trigger of an ability about one player (`build::grant_trigger_about`): say `Duration::EndOfYourNextTurn` where the ability's controller is meant"
            }
            Malformed::UntilTheirNextTurn => {
                "`Duration::UntilTheirNextTurn` is only for `Effect::ChangeRule`, and names one player, `Players::Target` or `Players::ThatPlayer`: say `Duration::UntilYourNextTurn` where the ability's controller is meant"
            }
            Malformed::WhileMonarch => {
                "`Duration::WhileMonarch` is only for `Effect::Modify`, and names one player, `Players::Target` or `Players::ThatPlayer`"
            }
            Malformed::DuringTheirNextTurn => {
                "`Duration::DuringTheirNextTurn` is only for `Effect::ChangeRule` with `When::Never` and `Governed::CastSpells`, `Governed::TakeStep` or `Governed::TakePhase`, `Governed::AttackYou`, `Governed::AttackYouOrYourPlaneswalkers` or `Governed::AttackYouOrYourPermanents` of `Players::ThatPlayer`, `Governed::PlayersCreaturesAttackPermanentIfAble`, `Governed::PlayersCreaturesAttackYouIfAble`, `Governed::Attack` of `Players::Target` for all creatures but `Objects::Those`, of a requirement to attack about a target or `Objects::Those`, or about the creatures of a `Players::Target`: nothing else waits for a player's next turn to begin"
            }
            Malformed::LookedAt => "Objects::LookedAt needs a preceding Effect::LookAt",
            Malformed::LastKnown => {
                "a condition or amount reads an object that an earlier instruction of the same effect moved: read it before the move, or read it of a target, whose numbers are kept, or of `Objects::Those`, whose controller is kept, or read a number of what was sacrificed of `Objects::Sacrificed`"
            }
            Malformed::NothingSacrificed => {
                "`Objects::Sacrificed` is what an earlier instruction of the same effect sacrificed, and none here can sacrifice: an amount of what a cost sacrificed reads `Objects::Paid(CostAction::Sacrifice)`"
            }
            Malformed::ReadsSacrificed => {
                "the power, toughness or counters of what the instruction before sacrificed are those of `Objects::Sacrificed`, not of `those()`, which are cards in a graveyard by now"
            }
            Malformed::StaleFlip => {
                "\"If you win the flip\" and \"if you lose the flip\" read the outcome of the instruction before, so ask right after `flip_coin`, and write both results as one `if_else(if_you_win_the_flip(), &won, &lost)`"
            }
            Malformed::Delayed => {
                "`Effect::Delay` or `TurnEffect::ExtraTurn` must name, by index, one of the face's own abilities whose trigger is delayed (`Trigger::next()`; for an extra turn, a step trigger of that turn), and a delay carries one object, not a set such as `Objects::All`. `Effect::Reflexive`, and `Rider::Triggers` or `Rider::WheneverCast` of a face's own mana ability, must name one whose trigger is `Trigger::REFLEXIVE`, which `Effect::Delay` may name only for a carried object this turn. `Effect::GrantTrigger` must name one whose trigger states a duration (`Trigger::until`) or, with `delay_about`, waits for that player's next step or next spell, which no `Effect::Delay` may name"
            }
            Malformed::Carried => {
                "`Objects::Carried` and `Amount::Carried` work only in a delayed triggered ability (`Trigger::next()`), `Objects::Carried` also in a \"becomes attached\", \"one or more ... enter\", \"blocks or becomes blocked by one or more creatures\" or \"one or more ... are put into exile\" trigger or in `Replacement::exiles_dying`, and `Amount::Carried` also in a damage, excess noncombat damage, scry, life-gain, \"whenever you attack\" \"one or more\" counters-put, `UntapsInUntapStep`, `DiesTotalingPower` or `DiceKept` trigger: name the object or the amount directly here"
            }
            Malformed::PlayersWho => {
                "`Recipients::PlayersWho` works only in `Effect::DealDamage`: name the players directly here"
            }
            Malformed::Tally => {
                "this tally is kept as yes or no, so it can only be compared with 0 or 1 this turn (`Condition::Compare` with `AtLeast 1`, `MoreThan 0`, `Equal 0` or `LessThan 1`); only `Tally::SpellsCast` is kept for `Span::ThisGame`, and the filter of `Tally::EnteredMatching`, `Tally::SacrificedMatching` or `Tally::ZoneMoves` reads only the object that moved and the players; `Tally::ZoneMoves` counts moves into a graveyard and from the battlefield into a hand, by controller only from the battlefield into a graveyard"
            }
            Malformed::CastBefore => {
                "`Amount::SpellsCastBefore` and the other counts of the spells cast before that one work only in a cast trigger (`TriggerEvent::Casts`), and `Amount::Paid(PaidAmount::TimesReplicated)` only in a \"when you cast this spell\" one (with `Subject::This`): move the instruction there"
            }
            Malformed::AttacksWithFilter => {
                "only \"attacks alone\" names a creature by filter; say \"this creature\" or \"equipped creature\""
            }
            Malformed::Granter => {
                "`Objects::Granter` works only in an ability the face grants (`.grants(...)`): an activated one whose effect does not also name `Objects::Paid`, or a \"whenever this creature attacks\", \"whenever this creature deals combat damage to a player\" or \"at the beginning of [a step]\" one, which names no `Objects::TriggeredOn`"
            }
            Malformed::Creator => {
                "`Objects::Creator` works only in a token's static ability that defines its power and toughness, as `Amount::Counters(Objects::Creator, _)`"
            }
            Malformed::TargetsTogether => {
                "`TargetSpec::sharing` takes `Quality::CreatureType` of a fixed number of permanents or graveyard cards (`Quality::Controller`, `Quality::PermanentType` or `Quality::CardType` of permanents), and `TargetSpec::total_at_most` an optional number of permanents or graveyard cards and `Amount::Fixed`, `Amount::X` or `Amount::Carried`. A target that shares a card type with an earlier one says so with `TargetSpec::sharing_card_type_with`, each of the two one required permanent, and one that shares a card type with what the ability triggered on with `TargetSpec::sharing_card_type_with_that`, and never with `Filter::SharesCardTypeWith`"
            }
            Malformed::BatchedTaps => {
                "\"you tap one or more\" needs \"triggers only once each turn\""
            }
            Malformed::BatchedTrigger => {
                "a batched trigger needs a filtered subject and a supported event: a zone change, a tap, excess damage or damage dealt to players"
            }
            Malformed::Acts => {
                "an act trigger's set holds acts of one kind (a player's, a permanent's, or day and night changing) and never `Act::Expend`, and day and night changing is for `Players::EachPlayer`"
            }
            Malformed::CycledThis => {
                "\"when you cycle this card\" works in the graveyard and in exile, as `Ability::when_cycled` writes it"
            }
            Malformed::Expends => {
                "the mana that an expend trigger or `Trigger::activates_spending` asks for must be 1 or more"
            }
            Malformed::DealtAtLeast => {
                "a trigger on being dealt N or more damage must say an N of 1 or more"
            }
            Malformed::FirstTime => {
                "\"for the first time each turn\" works only on a trigger about this object (`Subject::This`) or on `TriggerEvent::GainsLife` or `TriggerEvent::LosesLife`, and never on a delayed or batched one"
            }
            Malformed::PutCounter => {
                "`Condition::PutCounterThisTurn` asks only of lore counters put on `Objects::This`"
            }
            Malformed::EnteredOrCast => {
                "`Condition::EnteredOrCastFromYour` or `Condition::EnteredUncast` is only the whole `only_if` of an ability that triggers as a permanent enters, or its negation"
            }
            Malformed::FirstCounters => {
                "`Condition::FirstCountersThisTurn` is only the whole `only_if` of a `Trigger::counters_put` ability, or its negation, and asks of `Objects::TriggeredOn`; `Condition::FirstCountersOfKindThisTurn` also only of +1/+1 counters"
            }
            Malformed::FirstTap => {
                "`Condition::FirstTimeTappedThisTurn` is only the whole `only_if` of a `Trigger::becomes_tapped` ability, its negation, or the second of two in a `triggers_while` after `Condition::TurnOf`, and asks of `Objects::TriggeredOn`"
            }
            Malformed::OtherRingBearer => {
                "`Condition::ChoseOtherRingBearer` is only the whole `only_if` of a \"whenever the Ring tempts you\" ability, or its negation"
            }
            Malformed::TriggeredCounterKinds => {
                "`CounterEffect::PutOneOfEachTriggeredCounterKind` needs an ability with a batched `Trigger::counters_put` trigger"
            }
            Malformed::DoOnceWithoutChoice => {
                "\"do this only once each turn\" needs an effect that offers a choice: put the action in `may(...)`, `Effect::MayPay`, `Effect::MayPayAnyCounters` or `Effect::MayCast`"
            }
            Malformed::Departed => {
                "the permanent has left the battlefield, so an instruction that moves `that_card()` (`Objects::TriggeredOn`), now or from a delayed ability that carries it, moves nothing: name the card it became, `that_card_from_your_graveyard()` or `that_card_where_it_went()` (`Objects::TriggeredOnIn`)"
            }
            Malformed::TriggeredOn => {
                "`Objects::TriggeredOn` and a triggered ability, `Amount::TimesResolvedThisTurn` a triggered or activated one, and `ExileMatch::SharesTypeWithTriggeringSpell` a cast trigger: move the instruction into one"
            }
            Malformed::Chosen => {
                "`Effect::Choose` must pick exactly one object (a pick prompt with `most` 1), and a hidden pick, which may take up to `most` cards, must be optional and among the cards of a hand or library (`Objects::InZoneOf`)"
            }
            Malformed::KeywordChoice => {
                "`Effect::ModifyByChoice` needs two or more choices, each a `Modification::AddKeywords` of one keyword or a `Modification::AddProtection` of one color"
            }
            Malformed::ChosenSource => {
                "a filter on the sources of the abilities that mana pays for may read `Filter::Chosen` only as a direct part of a `Filter::All`"
            }
            Malformed::ManaCombination => {
                "`ManaGain::InAnyCombination` needs two or more colors: use `ManaGain::OfKind` for one"
            }
            Malformed::ZoneOf => {
                "`Objects::InZoneOf` takes only `Zone::Battlefield`, `Zone::Library`, `Zone::Hand` or `Zone::Graveyard`: for exile or the stack, use `Objects::All`"
            }
            Malformed::Permitted => {
                "the terms of an `Effect::PermitCast` have both `only_if` and a `status`, and a permission keeps one of them: remove one, or file a ticket for the missing vocabulary"
            }
            Malformed::OneAtATime => {
                "`for_each_player(...)` around only `Effect::Discard` or `Effect::SacrificeChosen` has the players choose one at a time: give that instruction the players themselves (`each_player()`), who all choose before anything moves, and read each one's own count with `Players::ThatPlayer`"
            }
            Malformed::CastPlayer => {
                "`Effect::MayCast` names one player: wrap it in `for_each_player(...)` with `Players::ThatPlayer` to give each player an offer in turn order"
            }
            Malformed::CastLimit => {
                "an `Effect::MayCast` with `free_below` must also be `CastTerms::free`"
            }
            Malformed::CastLimitOnCard => {
                "a cast offer's mana value limit is read of the spell, not the card: offer the \
                 cards with `Filter::Any` and use `CastTerms::spells` or `may_cast_below`"
            }
            Malformed::OfferTerms => {
                "the `terms` of an `Effect::MayCast` may set only `free`, `instead`, `any_mana`, a `spell` kind that a face alone decides and either `exiled_instead` or `bottomed_instead`: use `Effect::PermitCast` for the rest"
            }
            Malformed::ExilePlayer => {
                "`Effect::ExileUntil` and `Effect::RevealUntil` read one library: name one player, or wrap it in `for_each_player(...)` with `Players::ThatPlayer`"
            }
            Malformed::ChosenColor => {
                "`Modification::Chosen` works only for Color, CreatureType or BasicLandType (each add/set), and in a static ability for Keywords, or LandType (added, on a face with `.grants(&NONBASIC_LANDWALKS)`)"
            }
            Malformed::Room => {
                "an `Ability::room` belongs on a face of type Dungeon, and each name in its `leads_to` must be the name of another `Ability::room` of the same face, as the card prints it"
            }
            Malformed::EntersWith => {
                "`Replacement::enters_with_counters` takes `&Amount::Fixed(n)`, `&Amount::X`, `&Amount::Difference` of a fixed number and `Amount::X`, `&Amount::Paid(PaidAmount::TimesKicked)` on a face with multikicker, or `&Amount::Count` of `Objects::ExiledWithThis` (or of `Objects::Matching` over it), or `&Amount::Greatest(Stat::ManaValue, ..)` of cards in exile, or `&Amount::Tally` of `Players::You` this turn of `Tally::LandsEntered`, `Tally::InstantsAndSorceriesCast` or `Tally::CreaturesDied`, the last also of `Players::EachPlayer`, or of `Tally::LifeLost` or `Tally::DamageTaken` of `Players::EachOpponent` this turn, or `&Amount::Distinct(Quality::CreatureType, ..)` among permanents for others entering, or `&Amount::OTHER_SPELLS_CAST_BY_ANYONE`, or `&Amount::CommanderCasts` of `Players::You` for the permanent itself, or `&Amount::Sum` of two `&Amount::Count`s of other permanents: file a ticket for any other amount"
            }
            Malformed::OffBattlefieldSelfStatic => {
                "an off-battlefield self-static ability can add card types, subtypes, or colors, or set base power and toughness"
            }
            Malformed::Everywhere => {
                "`Objects::Everywhere` works only as what a static ability's `LayerSpec` affects, with no condition and with modifications that change types, add supertypes, or change subtypes, colors or keywords, or grant escape, retrace or dredge: elsewhere, use `Objects::All` with a zone"
            }
            Malformed::StatValue(_) => {
                "`Filter::Stat` compares with `StatValue::Amount` only where a caller evaluates it (not on a target, in the subject of a trigger other than on casting, in a set that a static ability reads, or in a cost), \"equal to\" as the subject filter of a cast trigger (`Trigger::casts`), \"equal to\" or \"at most\" as the filter of a search (`Effect::Search`, `Effect::SearchZones`), and \"greater than\" only of a mana value, or of a power against a target's power or a count, among the objects of an instruction, in a rule that prohibits casting spells or in a permanent's ban on attacking (`Governed::Attack` for `Players::You`): elsewhere, use `StatValue::Number` or `StatValue::X`, or file a ticket for the missing vocabulary. `StatValue::TriggeringPower` works only in the opposing creature's filter of a blocking trigger"
            }
            Malformed::SpellTargets => {
                "a 'spell that targets' filter is read only for a spell being cast or on the stack: `Filter::Targets` works only as the subject filter of a cast trigger (`Trigger::casts`), the filter of a spell target, or the spells of `Governed::SpellCosts`, and its `what` is `Recipients::Permanents` of `Objects::This` or of `Objects::All` on the battlefield, the stack or a graveyard, or `Recipients::Players` of `Players::You`, `Players::EachOpponent` or `Players::EachPlayer`"
            }
            Malformed::TwoStatValues => {
                "a filter compares stats with at most one value other than `StatValue::Number`, since its reader passes one evaluated number: file a ticket for the missing vocabulary"
            }
            Malformed::ChosenValues => {
                "a filter reads at most one chosen value, with no other value than `StatValue::Number`, since its reader passes one number for X, and `Filter::Chosen` names no player or word: write \"the chosen player's\" as `Filter::Whose(&Players::Chosen)`, or file a ticket for the missing vocabulary"
            }
            Malformed::CastCondition => {
                "a cast condition cannot read this permanent, its payments or a resolving spell"
            }
            Malformed::NeedsSource => {
                "a dungeon room or a designation's ability has no source object, and an emblem is a source only of damage, so they cannot use `Effect::DealDamage`, `Effect::FlipCoin`, `Effect::flip_coins`, `Effect::ExileLinked`, `Effect::ExileUntilThisLeaves`, `Effect::Mutate`, or `Effect::PutOntoBattlefield` with `attacking` or `linked`: use an instruction that needs no source, or file a ticket for the missing vocabulary"
            }
            Malformed::WardCost => {
                "`Ability::ward` takes `Cost::mana` of fixed mana, `CostPart::Life(n)` alone or with fixed mana, `CostPart::LifeFor(amount)` or `CostPart::GenericFor(amount)` alone, one `CostPart::discard` or `CostPart::discard_at_random`, one `CostPart::sacrifice` or `CostPart::sacrifice_n`, or `CostPart::waterbend(n)` beside n generic mana, and `Effect::OnStack(StackEffect::Ward)` belongs only in `Ability::ward`: file a ticket for any other ward cost"
            }
            Malformed::MayPayCost => {
                "`may_pay_any_times` takes mana alone, above {0}, without {X} or Phyrexian mana. `may_pay_cost` takes mana alone, `CostPart::Life(n)` alone or with mana, `CostPart::LifeFor(amount)`, `CostPart::GenericFor(amount)` or `CostPart::ManaForEach(color, amount)` alone, `CostPart::exile(n, Zone::Graveyard, ..)` alone or with mana, one `CostPart::PayCounters(kind, n)`, `CostPart::PayCountersFor(kind, amount)` or `CostPart::remove_n(kind, n)` with no mana, one `CostPart::collect_evidence(n)` or `CostPart::process(n)` with no mana, one part that taps, sacrifices or returns to hand a number of permanents with no mana, with n above 0, one `CostPart::discard`-like discard of a number of cards from hand, alone or with mana, one `CostPart::OneOf` of a `CostPart::discard` or a `CostPart::sacrifice` and `Cost::mana`, or one `CostPart::OneOf` of costs that each sacrifice a permanent or discard a card: file a ticket for any other optional payment"
            }
            Malformed::ChangeTargets => {
                "`StackEffect::ChangeTargets` changes the targets of its ability's target spell or ability (`Objects::Target` of a spec that can choose a spell or an ability on the stack), or with `TargetChange::ChangeOneTo` those of the spell that a cast trigger is about (`Objects::TriggeredOn`), or with `TargetChange::ChooseNew` those of its own spell (`Objects::This`) in an activated ability that works `on_the_stack()`, and `TargetChange::ChangeTheTarget` needs that spec to be `with_a_single_target()` or `Filter::Targets { only: true, .. }`. `StackEffect::RetargetByGreatestReveal` changes those of the spell or ability that a `TriggerEvent::ChoosesTargets` trigger is about (`Objects::TriggeredOn`)"
            }
            Malformed::GainControlOfSpell => {
                "`StackEffect::GainControl` takes control of its ability's target spell, and `StackEffect::CounterThenMayCopy` counters it: use `Objects::Target` of a spec that can choose a spell, such as `TargetSpec::spell()`"
            }
            Malformed::WhileControlled => {
                "`Duration::WhileControlled` (\"until you lose control of the spell or the permanent it becomes\") and `Duration::WhileAttached` (\"until it becomes unattached\") work only with `Effect::Modify` and `Effect::ChangeText`"
            }
            Malformed::WhileAffectedHas => {
                "`Duration::WhileAffectedHas` (\"for as long as [it] has a [kind] counter on it\") works only with `Effect::Modify`, and with `Effect::ChangeRule` of `Governed::AttackYouOrYourPlaneswalkers`, `Governed::AttackYouOrYourPermanents`, `Governed::BlocksOnly` or `Governed::GoadedMatching`"
            }
            Malformed::WhileAffectedMatches => {
                "`Duration::WhileAffectedMatches` (\"for as long as that creature is enchanted\") works only with `Effect::Modify`, and takes only `Filter::Enchanted { ours: false }` and `Filter::Equipped`"
            }
            Malformed::LastingDraws => {
                "`build::replace_draws_until` takes only `Duration::EndOfTurn`, `EndOfYourNextTurn`, `UntilYourNextTurn` and `Indefinite`"
            }
            Malformed::WhileAffectedTapped => {
                "`Duration::WhileAffectedTapped` (\"for as long as it remains tapped\", of what the effect is on) works only with an `Effect::ChangeRule` about permanents"
            }
            Malformed::UntilCastFromExile => {
                "`Duration::UntilThisCardCastFromExile` (\"until this card is cast from exile\") works only with an `Effect::Modify` that changes no controller and multiplies no power"
            }
            Malformed::ControllersNextCombat => {
                "`Duration::ControllersNextCombat` (\"during its controller's next combat phase\") works only with an `Effect::ChangeRule` of `Governed::MustAttack` about a target or `Objects::Those`"
            }
            Malformed::ReturnedByThis => {
                "`TriggerEvent::ReturnedByThis` (\"when an exiled card enters under your control this way\") is written only as `Trigger::returned_by_this`, in the ability that `delay_with(..., those())` makes"
            }
            Malformed::WhileAttachedToIt => {
                "`Duration::WhileAttachedToIt` (\"for as long as that Aura is attached to it\") works only with `Effect::BecomeCopy` and an `Effect::Modify` that only changes control, and names `Objects::This` or `Objects::Carried`"
            }
            Malformed::WhileTapped => {
                "`Duration::WhileTapped` (\"for as long as that creature remains tapped\") works only with `Effect::BecomeCopy` and names `Objects::Target`"
            }
            Malformed::PutOntoAttached => {
                "`Effect::PutOntoAttached` puts one card, the cards chosen before it, or the cards in a zone matching a filter onto the battlefield, never attacking: name one target, `Objects::Those`, `Objects::InZoneOf`, or `Objects::CardsIn`, or wrap it in `for_each_object(...)` with `Objects::Each`"
            }
            Malformed::WhileSource => {
                "`Duration::WhileSource` (\"for as long as [this permanent] ...\") works only with `Effect::Modify`, `Effect::ChangeRule` and `Effect::PermitCast` in a triggered or activated ability of a permanent, and `Effect::PermitCast` doesn't take `Duration::EndOfCombat`, and a shield that lasts while its source remains works only in such an ability, on a target or the source itself"
            }
            Malformed::KeptMana => {
                "mana kept by `ManaGain::Kept`, `ManaGain::KeptInColors` or `OneColorTerms::kept` lasts until `Duration::EndOfTurn` or `Duration::EndOfCombat`, and has no restriction; mana kept by `ManaGain::KeptRestricted` lasts until `Duration::EndOfTurn`"
            }
            Malformed::Suspend => {
                "`Ability::suspend(n, cost)` is followed by `SUSPEND_UPKEEP` and `SUSPEND_CAST`, in that order, and neither appears without it"
            }
            Malformed::Ante => {
                "a card with a `KeywordEffect::Ante` lists `Ability::ONLY_FOR_ANTE`, so that only a game for ante may have it"
            }
            Malformed::EquipQuality => {
                "`Ability::equip_quality` targets `creature_you_control()`'s two parts followed by one quality, a `Filter::Subtype` (\"Equip Human\"), a `Filter::AnyOf` of several of them (\"Equip Shaman, Warlock, or Wizard\"), a `Filter::Supertypes` (\"Equip legendary creature\") `Filter::Token` (\"Equip creature token\") or `Filter::Commander` (\"Equip commander\"), or is `Ability::equip_worthy`: file a ticket for any other equip quality"
            }
            Malformed::Craft => {
                "craft is `Ability::craft(Cost::of(mana, &CostPart::craft(Chosen::materials(filter, measure))))` as written, with two to four filters in `Chosen::materials_of_each(filters)`, and `CostPart::Materials` belongs only in it"
            }
            Malformed::EachExiledColor => {
                "\"for each color among the exiled cards, add one mana of that color\" is `Ability::mana_of(cost, &Term::EACH_EXILED_COLOR)` as written"
            }
            Malformed::RollAgain => {
                "`Effect::RollAgain` goes in a row of the `Effect::RollDie` it repeats: move it into that row's instructions"
            }
            Malformed::DieTable => {
                "`Effect::RollDie` rolls a die of at least one side, and its rows (`row(low, high, ...)`), in order, cover 1 to the die's sides once each, with \"N+\" written last as `row_up(N, ...)`. An `Effect::roll_dice` has `each_odd`, `each_even` and `rolled_exactly` rows alone and at most 20 sides: fix the rows"
            }
            Malformed::SizedToken => {
                "`Effect::CreateSizedTokens` creates a token of one face that has `Ability::sized_by_x()` and `*`/`*` power and toughness"
            }
            Malformed::Siege => {
                "every face with the subtype Siege lists `Ability::siege()` once, its intrinsic ability, and no other face lists it"
            }
            Malformed::Disturb => {
                "a transforming card with disturb lists `CastingOption::Disturb(cost)`, with the same cost, on its front face and on its back face, which is the face cast from the graveyard: add the front's `.casting(...)` to the back face. A back face that says \"If [this] would be put into a graveyard from anywhere, exile it instead\" lists `exile_this_instead_of_graveyard()`, not a replacement of every object of its name"
            }
            Malformed::MoreThanMeetsTheEye => {
                "a transforming card with More Than Meets the Eye lists `CastingOption::MoreThanMeetsTheEye(cost)`, with the same cost, on its front face and on its back face, which is the face cast for it: add the front's `.casting(...)` to the back face. A back face that says \"If [this] would be put into a graveyard from anywhere, exile it instead\" lists `exile_this_instead_of_graveyard()`, not a replacement of every object of its name"
            }
            Malformed::FaceDownCost => {
                "`CastingOption::Megamorph` belongs on a creature card's face, and `CastingOption::Disguise` on any face but an instant's or a sorcery's, which can't be turned face up"
            }
            Malformed::FlashCost => {
                "`CastingOption::AdditionalForFlash` lists the cost that buys flash, on a face that is no instant and has no flash: an optional cost of another spell is `CastingOption::Additional`"
            }
            Malformed::MillingManaAbility => {
                "an ability whose cost mills is no mana ability (CR 605.1a): write it `Ability::activated(cost)` with `.effect(&add_mana_of_kind(...))`, which uses the stack"
            }
            Malformed::DistinctFirst => {
                "`TargetSpec::distinct()` (\"another target\") excludes what earlier specs of its ability or mode chose, so it never goes on the first spec: drop it there"
            }
            Malformed::OtherOnSpell => {
                "a spell has no source on the battlefield for `TargetSpec::other()` to exclude: for \"another target\" after an earlier target of the spell, use `TargetSpec::distinct()`"
            }
            Malformed::UnreachedSpellAbility => {
                "a face has one `Ability::spell()`, so a second never happens: join the paragraphs' instructions in one spell ability with `sequence`, or name the other in the casting option that uses it"
            }
            Malformed::TooManyCastingOptions => {
                "a cast names each casting option of its face by a bit, and has `Castings::MOST` of them: file a ticket for a card that lists more"
            }
            Malformed::TooManyDistinct => {
                "at most four target specs of one ability or mode are linked by `TargetSpec::distinct()` (from the first through the last distinct one): file a ticket for the missing vocabulary"
            }
            Malformed::LostKeywords => {
                "`Modification::LoseKeywords` and `Modification::CantHaveKeywords` name one or more keyword abilities and no intrinsic mana ability (`Keywords::INTRINSIC_MANA`): for \"loses all abilities\", use `Modification::LoseAllAbilities`"
            }
            Malformed::Strive => {
                "`SpellCost::PerExtraTarget` belongs only in a spell's own cost increase, `Ability::rule_change(&RuleChange::spell_costs(Players::You, Filter::Any, SpellCost::PerExtraTarget(&cost))).on_the_stack().strive()`: file a ticket for any other per-target cost change"
            }
            Malformed::TargetLife => {
                "`SpellCost::Life` takes some life for the spells a static ability's filter accepts for what they target (`Filter::Targets`, alone or in `Filter::All`): a spell's own `SpellCost::LifePerTarget` takes some life for each of its targets, of `Filter::Any`, on the stack alone: file a ticket for any other life cost"
            }
            Malformed::ReductionSymbols => {
                "`SpellCost::LessMana` takes generic, colored and colorless symbols alone, and `SpellCost::LessColoredMana` and `SpellCost::MoreColoredMana` colored ones, for spells whose filter reads no target: file a ticket for a change with an {X}, hybrid or Phyrexian symbol"
            }
            Malformed::CastInstead => {
                "`CastTerms::instead` is the whole cost of the cast, of generic mana alone: drop `free` or `waterbends_mana_value`, or the colored, hybrid or {X} part of the cost"
            }
            Malformed::Choose => {
                "`CostPart::choose(&objects)` chooses among `Objects::All { zone, filter }`, or several of those joined by `Objects::And`"
            }
            Malformed::Haunt => {
                "`KeywordEffect::Haunt` belongs only in `Ability::haunt()` or `Ability::haunt_spell()`, and `TriggerEvent::HauntedCreatureDies` only on a face that has one of them"
            }
            Malformed::Anchors => {
                "a card with anchor words lists them with `.anchors(&[\"Sultai\", \"Abzan\"])`, chooses once with `Replacement::choose_as_enters(ChosenKind::Anchor)`, and marks each ability with `.anchored(n)`, its word's place in the list"
            }
            Malformed::ReducedX => {
                "`Ability::costs_less_mana_if` reduces a cost by mana known before any X is announced: use it on a cost with no {X}, with a reduction of no {X}"
            }
            Malformed::GenericX => {
                "`CostPart::waterbend_x()` pays for the {X} of the mana cost beside it: give that cost an {X}, or use `CostPart::waterbend(n)`"
            }
            Malformed::ManaChange => {
                "`Added::AnyColor(0)` adds no mana: pass at least 1 to `Added::AnyColor`; and a `ManaChange::Adds` that asks for a type of mana produced adds `Added::Of` that type; and an `Effect::ChangeMana` never adds `Added::Counted`"
            }
            Malformed::NotYet(_) => {
                "this vocabulary entry is declared, but no game carries it out until its mechanism is built (the entry is named in the error): build the mechanism and remove its refusal from `check`, or file a ticket for the missing vocabulary"
            }
        }
    }
}
