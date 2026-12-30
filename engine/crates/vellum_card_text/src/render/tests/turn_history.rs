//! What happened earlier in the turn, and "another" permanent, against Oracle text.

use crate::continuous::{LayerSpec, Modification};
use crate::effect::build::{
    add_counters, cards_in, change_rule, discard, draw, exile, exists, gain_life, if_then,
    may_cast_any_number_free, permanents, return_to_hand, sequence, target, top_of_library, yours,
};
use crate::prelude::{
    Ability, Amount, Comparison, Condition, Objects, Players, Span, Subtype, Tally, TargetSpec,
    Trigger, TurnStep, Types, Zone, ZoneMoves, mana_value_at_least, you,
};
use crate::render::render_ability;
use crate::{Effect, Filter, Keywords};

fn render(effect: &'static Effect) -> String {
    render_ability(&Ability::spell().effect(effect))
}

/// Green Goblin, Revenant.
#[test]
fn a_draw_for_each_discard_starts_its_own_sentence() {
    static REDRAW: Effect = sequence(&[
        discard(you(), 1),
        Effect::Draw {
            player: you(),
            count: Amount::Tally(Players::You, Tally::CardsDiscarded, Span::ThisTurn),
        },
    ]);
    assert_eq!(
        render(&REDRAW),
        "Discard a card. Then draw a card for each card you've discarded this turn."
    );
}

/// Spider-UK, and the same question with one creature and with none.
#[test]
fn creatures_that_entered_render_as_oracle_clauses() {
    const fn entered(comparison: Comparison, n: u8) -> Condition {
        Condition::Compare(
            Amount::Tally(Players::You, Tally::CreaturesEntered, Span::ThisTurn),
            comparison,
            Amount::Fixed(n),
        )
    }
    static TWO: Effect = if_then(entered(Comparison::AtLeast, 2), &draw(you(), 1));
    static ONE: Effect = if_then(entered(Comparison::AtLeast, 1), &draw(you(), 1));
    static NONE: Effect = if_then(entered(Comparison::Equal, 0), &draw(you(), 1));
    assert_eq!(
        render(&TWO),
        "If two or more creatures entered the battlefield under your control this turn, draw a card."
    );
    assert_eq!(
        render(&ONE),
        "If a creature entered the battlefield under your control this turn, draw a card."
    );
    assert_eq!(
        render(&NONE),
        "If no creature entered the battlefield under your control this turn, draw a card."
    );
}

/// Desperate Futurescribe, and a player who only scried.
#[test]
fn a_scry_or_surveil_this_turn_renders_as_oracle_clauses() {
    static EITHER: Effect = if_then(crate::phrases::you_scried_or_surveilled(), &draw(you(), 1));
    static SCRIED: Effect = if_then(
        Condition::Compare(
            Amount::Tally(Players::You, Tally::Scried, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ),
        &draw(you(), 1),
    );
    assert_eq!(
        render(&EITHER),
        "If you've scried or surveilled this turn, draw a card."
    );
    assert_eq!(render(&SCRIED), "If you've scried this turn, draw a card.");
}

/// Archive Trap, Cobra Trap, Summoning Trap and Inferno Trap.
#[test]
fn what_the_traps_ask_of_the_turn_renders_as_oracle_clauses() {
    const fn free_if(players: Players, tally: Tally, n: u8) -> Condition {
        Condition::Compare(
            Amount::Tally(players, tally, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(n),
        )
    }
    static SEARCHED: Effect = if_then(
        free_if(Players::EachOpponent, Tally::SearchedLibrary, 1),
        &draw(you(), 1),
    );
    static DESTROYED: Effect = if_then(
        free_if(Players::You, Tally::NoncreatureDestroyedByOpponent, 1),
        &draw(you(), 1),
    );
    static COUNTERED: Effect = if_then(
        free_if(Players::You, Tally::CreatureSpellCounteredByOpponent, 1),
        &draw(you(), 1),
    );
    static DAMAGED: Effect = if_then(
        free_if(Players::You, Tally::DistinctCreaturesDealtDamageTo, 2),
        &draw(you(), 1),
    );
    assert_eq!(
        render(&SEARCHED),
        "If an opponent searched their library this turn, draw a card."
    );
    assert_eq!(
        render(&DESTROYED),
        "If a noncreature permanent under your control was destroyed this turn by a spell or \
         ability an opponent controlled, draw a card."
    );
    assert_eq!(
        render(&COUNTERED),
        "If a creature spell you cast this turn was countered by a spell or ability an opponent \
         controlled, draw a card."
    );
    assert_eq!(
        render(&DAMAGED),
        "If you've been dealt damage by two or more creatures this turn, draw a card."
    );
}

/// The Battlefront cards' amount, and a condition on it.
#[test]
fn the_opponents_you_attacked_this_turn_render_as_oracle_clauses() {
    const ATTACKED: Amount = Amount::Tally(Players::You, Tally::OpponentsAttacked, Span::ThisTurn);
    static GAINED: Effect = Effect::GainLife {
        player: you(),
        amount: ATTACKED,
    };
    static DRAWN: Effect = Effect::Draw {
        player: you(),
        count: ATTACKED,
    };
    static ASKED: Effect = if_then(
        Condition::Compare(ATTACKED, Comparison::AtLeast, Amount::Fixed(2)),
        &draw(you(), 1),
    );
    assert_eq!(
        render(&GAINED),
        "You gain life equal to the number of opponents you attacked this turn."
    );
    assert_eq!(
        render(&DRAWN),
        "Draw a card for each opponent you attacked this turn."
    );
    assert_eq!(
        render(&ASKED),
        "If you attacked two or more opponents this turn, draw a card."
    );
}

/// Rhino, Barreling Brute, and the same question negated and asked of an opponent.
#[test]
fn a_kind_of_spell_cast_this_turn_renders_as_an_oracle_clause() {
    static YOU: Condition = Condition::CastSpellThisTurn(Players::You, &mana_value_at_least(4));
    static CAST: Effect = if_then(YOU, &gain_life(you(), 1));
    static NOT_CAST: Effect = if_then(Condition::Not(&YOU), &gain_life(you(), 1));
    static OPPONENT: Effect = if_then(
        Condition::CastSpellThisTurn(Players::EachOpponent, &mana_value_at_least(4)),
        &gain_life(you(), 1),
    );
    assert_eq!(
        render(&CAST),
        "If you've cast a spell with mana value 4 or greater this turn, you gain 1 life."
    );
    assert_eq!(
        render(&NOT_CAST),
        "If you haven't cast a spell with mana value 4 or greater this turn, you gain 1 life."
    );
    assert_eq!(
        render(&OPPONENT),
        "If an opponent has cast a spell with mana value 4 or greater this turn, you gain 1 life."
    );
}

/// Deepway Navigator's and Lasting Tarfire's conditions, each negated and asked of an opponent.
#[test]
fn attacking_with_several_and_putting_a_counter_render_as_oracle_clauses() {
    static MERFOLK: Filter = Filter::Subtype(Subtype::Merfolk);
    static CREATURE: Filter = Filter::Types(Types::CREATURE);
    static ATTACKED: Condition = Condition::AttackedWithAtLeast(Players::You, &MERFOLK, 3);
    static PUT: Condition = Condition::PutCounterOnThisTurn(Players::You, &CREATURE);
    static CASES: [(Effect, &str); 6] = [
        (
            if_then(ATTACKED, &draw(you(), 1)),
            "If you attacked with three or more Merfolk this turn, draw a card.",
        ),
        (
            if_then(Condition::Not(&ATTACKED), &draw(you(), 1)),
            "If you didn't attack with three or more Merfolk this turn, draw a card.",
        ),
        (
            if_then(
                Condition::AttackedWithAtLeast(Players::EachOpponent, &MERFOLK, 3),
                &draw(you(), 1),
            ),
            "If an opponent attacked with three or more Merfolk this turn, draw a card.",
        ),
        (
            if_then(PUT, &draw(you(), 1)),
            "If you put a counter on a creature this turn, draw a card.",
        ),
        (
            if_then(Condition::Not(&PUT), &draw(you(), 1)),
            "If you didn't put a counter on a creature this turn, draw a card.",
        ),
        (
            if_then(
                Condition::PutCounterOnThisTurn(Players::EachOpponent, &CREATURE),
                &draw(you(), 1),
            ),
            "If an opponent put a counter on a creature this turn, draw a card.",
        ),
    ];
    for (effect, text) in &CASES {
        assert_eq!(render(effect), *text);
    }
}

/// Doc Ock, Sinister Scientist.
#[test]
fn another_of_a_subtype_renders_as_an_oracle_clause() {
    static HIDDEN: LayerSpec = LayerSpec {
        affected: Objects::This,
        condition: Some(exists(&Objects::Other(&permanents(Filter::All(&[
            Filter::Subtype(Subtype::Villain),
            yours(),
        ]))))),
        modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
    };
    assert_eq!(
        render_ability(&Ability::static_ability(&HIDDEN)),
        "As long as you control another Villain, this permanent has hexproof."
    );
}

/// Insatiable Skittermaw: void's words, with the ability word before them, on no face.
#[test]
fn void_renders_its_ability_word_and_both_halves() {
    static ABILITY: Ability = Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
        .only_if(&Condition::VOID)
        .effect(&draw(you(), 1));
    assert_eq!(
        render_ability(&ABILITY),
        "Void — At the beginning of your end step, if a nonland permanent left the battlefield \
         this turn or a spell was warped this turn, draw a card."
    );
}

/// Each half of void asked of one player, and asked not to have happened.
#[test]
fn nonlands_that_left_and_warped_spells_render_for_one_player() {
    const fn asks(who: Players, tally: Tally, comparison: Comparison, n: u8) -> Condition {
        Condition::Compare(
            Amount::Tally(who, tally, Span::ThisTurn),
            comparison,
            Amount::Fixed(n),
        )
    }
    static LEFT: Effect = if_then(
        asks(Players::You, Tally::NonlandsLeft, Comparison::AtLeast, 1),
        &draw(you(), 1),
    );
    static NONE_LEFT: Effect = if_then(
        asks(
            Players::EachPlayer,
            Tally::NonlandsLeft,
            Comparison::Equal,
            0,
        ),
        &draw(you(), 1),
    );
    static WARPED: Effect = if_then(
        asks(Players::You, Tally::SpellsWarped, Comparison::AtLeast, 1),
        &draw(you(), 1),
    );
    static NONE_WARPED: Effect = if_then(
        asks(Players::You, Tally::SpellsWarped, Comparison::Equal, 0),
        &draw(you(), 1),
    );
    assert_eq!(
        render(&LEFT),
        "If a nonland permanent left the battlefield under your control this turn, draw a card."
    );
    assert_eq!(
        render(&NONE_LEFT),
        "If no nonland permanent left the battlefield this turn, draw a card."
    );
    assert_eq!(
        render(&WARPED),
        "If you warped a spell this turn, draw a card."
    );
    assert_eq!(
        render(&NONE_WARPED),
        "If you didn't warp a spell this turn, draw a card."
    );
}

/// The permanents a filter accepts that entered, as an amount and compared with a number.
#[test]
fn matching_permanents_that_entered_render_as_an_amount_and_a_condition() {
    const RIDES: Filter = Filter::AnyOf(&[
        Filter::Subtype(Subtype::Mount),
        Filter::Subtype(Subtype::Vehicle),
    ]);
    const ENTERED: Amount =
        Amount::Tally(Players::You, Tally::EnteredMatching(&RIDES), Span::ThisTurn);
    static DRAWS: Effect = Effect::Draw {
        player: Players::You,
        count: ENTERED,
    };
    static IF_TWO: Effect = if_then(
        Condition::Compare(ENTERED, Comparison::AtLeast, Amount::Fixed(2)),
        &draw(you(), 1),
    );
    static IF_NONE: Effect = if_then(
        Condition::Compare(ENTERED, Comparison::Equal, Amount::Fixed(0)),
        &draw(you(), 1),
    );
    static ABILITIES: [Ability; 3] = [
        Ability::spell().effect(&DRAWS),
        Ability::spell().effect(&IF_TWO),
        Ability::spell().effect(&IF_NONE),
    ];
    let [draws, if_two, if_none] = ABILITIES.each_ref().map(render_ability);
    assert_eq!(
        draws,
        "Draw a number of cards equal to the number of Mounts and/or Vehicles that entered the \
         battlefield under your control this turn."
    );
    assert_eq!(
        if_two,
        "If two or more Mounts and/or Vehicles entered the battlefield under your control this \
         turn, draw a card."
    );
    assert_eq!(
        if_none,
        "If no Mount or Vehicle entered the battlefield under your control this turn, draw a card."
    );
}

/// Freerunning's question (Eagle Vision), as a condition of its own.
#[test]
fn combat_damage_dealt_with_a_creature_renders_with_its_source() {
    static ASSASSIN: Filter = Filter::Subtype(Subtype::Assassin);
    const fn dealt(players: Players) -> Condition {
        Condition::DealtCombatDamageWith {
            players,
            sources: &ASSASSIN,
        }
    }
    static YOU: Condition = dealt(Players::You);
    static IF_YOU: Effect = if_then(dealt(Players::You), &draw(you(), 1));
    static IF_NOT: Effect = if_then(Condition::Not(&YOU), &draw(you(), 1));
    static IF_OPPONENT: Effect = if_then(dealt(Players::EachOpponent), &draw(you(), 1));
    assert_eq!(
        render(&IF_YOU),
        "If you dealt combat damage to a player this turn with an Assassin, draw a card."
    );
    assert_eq!(
        render(&IF_NOT),
        "If you didn't deal combat damage to a player this turn with an Assassin, draw a card."
    );
    assert_eq!(
        render(&IF_OPPONENT),
        "If an opponent dealt combat damage to a player this turn with an Assassin, draw a card."
    );
}

/// Whom the source of an ability dealt combat damage, alone and beside another source, and whether
/// a counter was put on it.
#[test]
fn what_happened_to_the_source_this_turn_renders() {
    static DRAGON: Filter = Filter::Subtype(Subtype::Dragon);
    static OR_A_DRAGON: Condition = Condition::Any(&[
        Condition::DealtCombatDamageByThis(Players::You),
        Condition::DealtCombatDamageBy {
            players: Players::You,
            sources: &DRAGON,
        },
    ]);
    static FOR_EACH: Effect = Effect::Draw {
        player: Players::You,
        count: Amount::PlayersWho(Players::EachOpponent, &OR_A_DRAGON),
    };
    static BY_THIS: Condition = Condition::DealtCombatDamageByThis(Players::EachOpponent);
    static IF_NONE: Effect = if_then(Condition::Not(&BY_THIS), &draw(you(), 1));
    static PUT: Condition = Condition::ReceivedCounterThisTurn(Objects::This);
    static IF_PUT: Effect = if_then(PUT, &draw(you(), 1));
    static IF_NOT_PUT: Effect = if_then(Condition::Not(&PUT), &draw(you(), 1));
    static LOST: Condition = Condition::LostLifeThisTurn(Players::You);
    static EACH_LOST: Effect = draw(Players::Who(&Players::EachOpponent, &LOST), 1);
    let said = [&FOR_EACH, &IF_NONE, &IF_PUT, &IF_NOT_PUT, &EACH_LOST].map(render);
    assert_eq!(
        said,
        [
            "Draw a card for each opponent who was dealt combat damage by this spell or a Dragon this turn.",
            "If no opponent was dealt combat damage by this spell this turn, draw a card.",
            "If a counter was put on this spell this turn, draw a card.",
            "If no counter was put on this spell this turn, draw a card.",
            "Each opponent who lost life this turn draws a card.",
        ]
    );
}

/// What moved between zones, as an amount, after "for each" and compared with a number.
#[test]
fn moves_between_zones_render_as_an_amount_and_a_condition() {
    const NONTOKEN: Filter =
        Filter::All(&[Filter::Types(Types::CREATURE), Filter::Not(&Filter::Token)]);
    const ANY: Filter = Filter::Any;
    const fn count(players: Players, moves: ZoneMoves) -> Amount {
        Amount::Tally(players, Tally::ZoneMoves(moves), Span::ThisTurn)
    }
    const fn draws(count: Amount) -> Effect {
        Effect::Draw {
            player: Players::You,
            count,
        }
    }
    const fn at_least(players: Players, moves: ZoneMoves, n: u8) -> Condition {
        Condition::Compare(count(players, moves), Comparison::AtLeast, Amount::Fixed(n))
    }
    const YOURS: ZoneMoves = ZoneMoves::put_into_graveyard(&NONTOKEN, Some(Zone::Battlefield));
    const DIED: ZoneMoves = ZoneMoves::died(&NONTOKEN);
    static FOR_EACH: Effect = draws(count(Players::You, YOURS));
    static EVERY_DEATH: Effect = Effect::GainLife {
        player: Players::You,
        amount: Amount::Times(2, &count(Players::EachPlayer, DIED)),
    };
    static RETURNED: Effect = if_then(
        at_least(Players::You, ZoneMoves::put_into_hand(&ANY), 1),
        &draw(you(), 1),
    );
    static ONE_DIED: Effect = if_then(at_least(Players::You, DIED, 1), &draw(you(), 1));
    static BURIED: Effect = if_then(
        at_least(
            Players::EachPlayer,
            ZoneMoves::put_into_graveyard(&NONTOKEN, None),
            3,
        ),
        &draw(you(), 1),
    );
    static ABILITIES: [Ability; 5] = [
        Ability::spell().effect(&FOR_EACH),
        Ability::spell().effect(&EVERY_DEATH),
        Ability::spell().effect(&RETURNED),
        Ability::spell().effect(&ONE_DIED),
        Ability::spell().effect(&BURIED),
    ];
    assert_eq!(
        ABILITIES.each_ref().map(render_ability),
        [
            "Draw a card for each nontoken creature put into your graveyard from the battlefield \
             this turn.",
            "You gain 2 life for each nontoken creature that died this turn.",
            "If a permanent was put into your hand from the battlefield this turn, draw a card.",
            "If a nontoken creature died under your control this turn, draw a card.",
            "If three or more creature cards were put into graveyards from anywhere this turn, \
             draw a card.",
        ]
    );
}

/// "Return to your hand all creature cards in your graveyard that were put there from the
/// battlefield this turn" (Gleancrawler).
#[test]
fn cards_put_there_this_turn_render_after_their_graveyard() {
    static RETURNS: Effect = return_to_hand(cards_in(
        Zone::Graveyard,
        &you(),
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::PutIntoGraveyardThisTurn {
                from: Some(Zone::Battlefield),
            },
        ]),
    ));
    assert_eq!(
        render(&RETURNS),
        "Return to your hand all creature cards in your graveyard that were put there from the \
         battlefield this turn."
    );
}

/// "Each nonland card in that player's graveyard that was put there from the battlefield this
/// turn" (Wreck Hunter): one of the cards counted is said as several are.
#[test]
fn a_counted_card_put_there_this_turn_renders_after_its_graveyard() {
    static DRAWS: Effect = Effect::Draw {
        player: you(),
        count: Amount::Count(&cards_in(
            Zone::Graveyard,
            &you(),
            Filter::PutIntoGraveyardThisTurn {
                from: Some(Zone::Battlefield),
            },
        )),
    };
    assert_eq!(
        render(&DRAWS),
        "Draw a card for each card in your graveyard that was put there from the battlefield this \
         turn."
    );
}

/// "Exile target creature card from an opponent's graveyard that was put there from the
/// battlefield this turn" (Lobelia Sackville-Baggins).
#[test]
fn an_opponents_graveyard_target_names_its_graveyard_once() {
    static EXILES: Ability = Ability::spell()
        .target(&TargetSpec::graveyard_card(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::EachOpponent),
            Filter::PutIntoGraveyardThisTurn {
                from: Some(Zone::Battlefield),
            },
        ])))
        .effect(&exile(target()));
    assert_eq!(
        render_ability(&EXILES),
        "Exile target creature card from an opponent's graveyard that was put there from the \
         battlefield this turn."
    );
}

/// Shaile, Dean of Radiance.
#[test]
fn creatures_that_entered_under_your_control_say_so() {
    static COUNTERS: Effect = add_counters(
        permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::EnteredUnderYouThisTurn,
        ])),
        crate::CounterKind::PlusOne,
        1,
    );
    assert_eq!(
        render(&COUNTERS),
        "Put a +1/+1 counter on each creature that entered the battlefield under your control \
         this turn."
    );
}

/// Teachings of the Archaics, and Revel in Silence.
#[test]
fn an_opponents_larger_hand_and_two_bans_are_each_said_once() {
    use crate::{Duration, Governed, RuleChange, When};
    const HAND: Amount = Amount::Count(&cards_in(Zone::Hand, &Players::You, Filter::Any));
    const fn ban(what: Governed) -> RuleChange {
        RuleChange {
            players: Players::EachOpponent,
            what,
            when: When::Never,
        }
    }
    static MORE: Effect = if_then(
        Condition::Compare(
            Amount::Most(Players::EachOpponent, &HAND),
            Comparison::AtLeast,
            Amount::Plus(4, &HAND),
        ),
        &draw(you(), 3),
    );
    static SPELLS: RuleChange = ban(Governed::CastSpells(Filter::Any));
    static LOYALTY: RuleChange = ban(Governed::ActivateLoyaltyAbilities(permanents(
        Filter::Types(Types::PLANESWALKER),
    )));
    static BANS: Effect = sequence(&[
        change_rule(&SPELLS, Duration::EndOfTurn),
        change_rule(&LOYALTY, Duration::EndOfTurn),
        draw(you(), 1),
    ]);
    assert_eq!(
        render(&MORE),
        "If an opponent has at least four more cards in hand than you, draw three cards."
    );
    assert_eq!(
        render(&BANS),
        "Your opponents can't cast spells or activate planeswalkers' loyalty abilities this \
         turn. Draw a card."
    );
}

/// Codespell Cleric's intervening "if", asked as its spell became cast.
#[test]
fn a_permanents_number_among_the_spells_cast_renders_as_oracle_text() {
    const NUMBER: Condition = Condition::Compare(
        Amount::Tally(Players::You, Tally::SpellsCast, Span::ThisTurn),
        Comparison::Equal,
        Amount::Fixed(2),
    );
    static SECOND: Ability = Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::AsCast(&NUMBER))
        .effect(&draw(you(), 1));
    assert_eq!(
        render_ability(&SECOND),
        "When this permanent enters, if it was the second spell you cast this turn, draw a card."
    );
}

/// Permafrost Trap: any one opponent having had it is enough, so not "each opponent's".
#[test]
fn what_entered_under_an_opponent_is_said_of_an_opponent() {
    static THEIRS: Effect = if_then(
        Condition::EnteredThisTurnUnder {
            players: Players::EachOpponent,
            filter: &Filter::Types(Types::CREATURE),
            another: false,
        },
        &draw(you(), 1),
    );
    assert_eq!(
        render(&THEIRS),
        "If an opponent had a creature enter the battlefield under their control this turn, draw \
         a card."
    );
}

/// Nemesis Trap: a count of at least one attacking permanent.
#[test]
fn one_attacking_permanent_of_a_kind_is_said_to_be_attacking() {
    static WHITE: Effect = if_then(
        Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Colors(crate::Colors::WHITE),
                Filter::Attacking,
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ),
        &draw(you(), 1),
    );
    assert_eq!(
        render(&WHITE),
        "If a white creature is attacking, draw a card."
    );
}

/// Captain Benjamin Sisko's count, The Caretaker's condition and a comparison with two.
#[test]
fn dilemmas_faced_render_as_oracle_clauses() {
    const FACED: Amount = Amount::Tally(Players::You, Tally::DilemmasFaced, Span::ThisTurn);
    static EACH: Effect = Effect::Draw {
        player: you(),
        count: FACED,
    };
    static ONE: Effect = if_then(
        Condition::Compare(FACED, Comparison::AtLeast, Amount::Fixed(1)),
        &draw(you(), 1),
    );
    static TWO: Effect = if_then(
        Condition::Compare(FACED, Comparison::AtLeast, Amount::Fixed(2)),
        &draw(you(), 1),
    );
    assert_eq!(
        render(&EACH),
        "Draw a card for each dilemma you've faced this turn."
    );
    assert_eq!(
        render(&ONE),
        "If you faced a dilemma this turn, draw a card."
    );
    assert_eq!(
        render(&TWO),
        "If you faced two or more dilemmas this turn, draw a card."
    );
}

/// April O'Neil, Hacktivist's count, and comparisons of it with one and with three.
#[test]
fn card_types_among_spells_cast_render_as_oracle_clauses() {
    const TYPES: Amount = Amount::Tally(Players::You, Tally::SpellCardTypes, Span::ThisTurn);
    static EACH: Effect = Effect::Draw {
        player: you(),
        count: TYPES,
    };
    static ONE: Effect = if_then(
        Condition::Compare(TYPES, Comparison::AtLeast, Amount::Fixed(1)),
        &draw(you(), 1),
    );
    static THREE: Effect = if_then(
        Condition::Compare(TYPES, Comparison::AtLeast, Amount::Fixed(3)),
        &draw(you(), 1),
    );
    assert_eq!(
        render(&EACH),
        "Draw a card for each card type among spells you've cast this turn."
    );
    assert_eq!(
        render(&ONE),
        "If you've cast a spell this turn, draw a card."
    );
    assert_eq!(
        render(&THREE),
        "If there are three or more card types among spells you've cast this turn, draw a card."
    );
}

/// Captain Benjamin Sisko's limit on what is cast is a count, which has to be named: "X or less"
/// would leave X without a meaning.
#[test]
fn a_counted_limit_on_free_casts_is_named() {
    static CAST: Effect = may_cast_any_number_free(
        you(),
        top_of_library(&Players::You, 5),
        Amount::Plus(1, &Amount::Count(&permanents(Filter::Whose(&Players::You)))),
    );
    let text = render(&CAST);
    assert!(
        text.contains("with mana value less than or equal to the number of permanents you control"),
        "{text}"
    );
}

/// Hemmer, Fixing What Is Broken: "Spacecraft" is its own plural.
#[test]
fn spacecraft_is_its_own_plural() {
    static HEXPROOF: LayerSpec = LayerSpec {
        affected: permanents(Filter::Subtype(Subtype::Spacecraft)),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::HEXPROOF)],
    };
    assert_eq!(
        render_ability(&Ability::static_ability(&HEXPROOF)),
        "All Spacecraft have hexproof."
    );
}

/// Gul Dukat, Colonial Prefect: inside an instruction for each opponent, the life is that
/// player's, not the opponents' total.
#[test]
fn life_lost_by_the_player_already_named() {
    static LOSE: Effect = Effect::LoseLife {
        player: Players::ThatPlayer,
        amount: Amount::Tally(Players::ThatPlayer, Tally::LifeLost, Span::ThisTurn),
    };
    static DRAIN: Effect = crate::effect::build::for_each_player(Players::EachOpponent, &LOSE);
    assert_eq!(
        render(&DRAIN),
        "Each opponent loses life equal to the life that player lost this turn."
    );
}

/// Idol of Oblivion's condition and Thalisse's number.
#[test]
fn tokens_created_render_as_oracle_clauses() {
    const CREATED: Amount = Amount::Tally(Players::You, Tally::TokensCreated, Span::ThisTurn);
    static ONE: Effect = if_then(
        Condition::Compare(CREATED, Comparison::AtLeast, Amount::Fixed(1)),
        &draw(you(), 1),
    );
    static EACH: Effect = Effect::Draw {
        player: you(),
        count: CREATED,
    };
    assert_eq!(
        render(&ONE),
        "If you created a token this turn, draw a card."
    );
    assert_eq!(
        render(&EACH),
        "Draw a number of cards equal to the number of tokens you created this turn."
    );
}

/// Welcome the Dead's number, two counts of the same cards from two zones. Counts of different
/// cards stay two amounts.
#[test]
fn cards_put_into_a_graveyard_from_either_zone_render_as_one_number() {
    const fn from(filter: &'static Filter, zone: Zone) -> Amount {
        Amount::Tally(
            Players::You,
            Tally::ZoneMoves(ZoneMoves::put_into_graveyard(filter, Some(zone))),
            Span::ThisTurn,
        )
    }
    static CARDS: Filter = Filter::Not(&Filter::Token);
    static CREATURES: Filter = Filter::All(&[Filter::Types(Types::CREATURE), CARDS]);
    static HAND: Amount = from(&CARDS, Zone::Hand);
    static LIBRARY: Amount = from(&CARDS, Zone::Library);
    static CREATURE_CARDS: Amount = from(&CREATURES, Zone::Library);
    static EITHER: Effect = Effect::Draw {
        player: you(),
        count: Amount::Sum(&HAND, &LIBRARY),
    };
    static DIFFERENT: Effect = Effect::Draw {
        player: you(),
        count: Amount::Sum(&HAND, &CREATURE_CARDS),
    };
    assert_eq!(
        render(&EITHER),
        "Draw a number of cards equal to the number of cards that were put into your graveyard \
         from your hand or library this turn."
    );
    assert!(render(&DIFFERENT).contains(" plus "));
}

/// Rootha, Mastering the Moment's X, and First Family's two instructions of one X.
#[test]
fn numbers_of_the_spells_cast_render_as_oracle_clauses() {
    static INSTANT_OR_SORCERY: Filter =
        Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]);
    static GAIN: Effect = Effect::GainLife {
        player: you(),
        amount: Amount::Tally(
            Players::You,
            Tally::GreatestCastManaValue(&INSTANT_OR_SORCERY),
            Span::ThisTurn,
        ),
    };
    static BOTH: Effect = sequence(&[
        Effect::Draw {
            player: you(),
            count: Amount::PermanentAndSpellColorsThisTurn,
        },
        Effect::GainLife {
            player: you(),
            amount: Amount::PermanentAndSpellColorsThisTurn,
        },
    ]);
    assert_eq!(
        render(&GAIN),
        "You gain life equal to the greatest mana value among instant and sorcery spells you've \
         cast this turn."
    );
    assert_eq!(
        render_ability(&Ability::spell().where_x().effect(&BOTH)),
        "You draw X cards and gain X life, where X is the number of colors among permanents you \
         control and spells you've cast this turn."
    );
}
