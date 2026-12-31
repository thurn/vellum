use crate::effect::{Condition, Players, TurnPoint};
use crate::prelude::{Ability, Cost, Effect, gain_life, you};
use crate::render::render_ability;
use crate::trigger::Trigger;
use crate::{Colors, Filter, TurnPhase, TurnStep, Types};

static GAIN: Effect = gain_life(you(), 1);

const fn at(turn: Option<Players>, point: TurnPoint) -> Condition {
    Condition::During { turn, point }
}

/// Each condition of "Activate only [when].", as Oracle text says it: Augur il-Vec, Alaborn
/// Veteran, Heart Wolf and the casting conditions of Defiant Stand-shaped spells.
#[test]
fn an_activation_only_during_a_point_in_the_turn_renders_its_oracle_phrase() {
    static ROWS: [(Condition, &str); 11] = [
        (
            at(Some(Players::You), TurnPoint::Step(TurnStep::Upkeep)),
            "during your upkeep",
        ),
        (
            at(
                Some(Players::You),
                TurnPoint::BeforeStep(TurnStep::DeclareAttackers),
            ),
            "during your turn, before attackers are declared",
        ),
        (
            at(None, TurnPoint::BeforeStep(TurnStep::DeclareAttackers)),
            "before attackers are declared",
        ),
        (
            at(None, TurnPoint::Phase(TurnPhase::Combat)),
            "during combat",
        ),
        (
            at(None, TurnPoint::Step(TurnStep::DeclareAttackers)),
            "during the declare attackers step",
        ),
        (
            at(
                Some(Players::EachOpponent),
                TurnPoint::Step(TurnStep::Upkeep),
            ),
            "during an opponent's upkeep",
        ),
        (
            at(Some(Players::You), TurnPoint::Step(TurnStep::End)),
            "during your end step",
        ),
        (
            at(Some(Players::You), TurnPoint::Phase(TurnPhase::Main)),
            "during your main phase",
        ),
        (
            Condition::All(&[
                at(None, TurnPoint::Phase(TurnPhase::Combat)),
                at(None, TurnPoint::BeforeStep(TurnStep::DeclareBlockers)),
            ]),
            "during combat before blockers are declared",
        ),
        (
            at(None, TurnPoint::AfterBlockersDeclared),
            "during combat after blockers are declared",
        ),
        (
            Condition::Any(&[
                at(None, TurnPoint::BeforeStep(TurnStep::BeginningOfCombat)),
                at(None, TurnPoint::InPhaseBefore(TurnStep::DeclareBlockers)),
            ]),
            "before combat or during combat before blockers are declared",
        ),
    ];
    for (condition, phrase) in &ROWS {
        let ability = Ability::activated(Cost::TAP)
            .effect(&GAIN)
            .only_if(condition);
        assert_eq!(
            render_ability(&ability),
            format!("{{T}}: You gain 1 life. Activate only {phrase}.")
        );
    }
}

/// "Activate only during your upkeep and only once each turn."
#[test]
fn a_point_in_the_turn_and_once_each_turn_render_together() {
    static UPKEEP: Condition = at(Some(Players::You), TurnPoint::Step(TurnStep::Upkeep));
    let ability = Ability::activated(Cost::TAP)
        .effect(&GAIN)
        .only_if(&UPKEEP)
        .once_each_turn();
    assert_eq!(
        render_ability(&ability),
        "{T}: You gain 1 life. Activate only during your upkeep and only once each turn."
    );
}

/// Dovin's Acuity's "Whenever you cast an instant spell during your main phase": when in the
/// turn the event counts is said after it.
#[test]
fn a_trigger_during_a_point_in_the_turn_says_it_after_the_event() {
    static CAST: Trigger = Trigger::casts(Players::You, Filter::Types(Types::INSTANT));
    static MAIN: Condition = at(Some(Players::You), TurnPoint::Phase(TurnPhase::Main));
    let ability = Ability::triggered(&CAST)
        .triggers_while(&MAIN)
        .effect(&GAIN);
    assert_eq!(
        render_ability(&ability),
        "Whenever you cast an instant spell during your main phase, you gain 1 life."
    );
}

/// Wedding Ring's "Whenever an opponent who controls an artifact named Wedding Ring draws a card
/// during their turn": what the player of the event controls is said of them.
#[test]
fn a_trigger_on_a_player_who_controls_something_names_it_with_the_player() {
    use crate::effect::{Amount, Comparison, Objects};
    static DRAWS: Trigger = Trigger::draws(Players::EachOpponent);
    static ARTIFACTS: Objects = Objects::InZoneOf {
        zone: crate::Zone::Battlefield,
        players: &Players::ThatPlayer,
        filter: Filter::Types(Types::ARTIFACT),
    };
    static WHILE: Condition = Condition::All(&[
        Condition::Compare(
            Amount::Count(&ARTIFACTS),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ),
        Condition::TurnOf(Players::ThatPlayer),
    ]);
    let ability = Ability::triggered(&DRAWS)
        .triggers_while(&WHILE)
        .effect(&GAIN);
    assert_eq!(
        render_ability(&ability),
        "Whenever an opponent who controls an artifact draws a card during their turn, you gain \
         1 life."
    );
}

#[test]
fn cast_conditions_precede_the_spells_instructions() {
    use crate::{Face, definition::card, render::render};
    static DURING: Condition = at(None, TurnPoint::Step(TurnStep::DeclareAttackers));
    static FACES: &[Face] = &[Face::EMPTY
        .types(Types::INSTANT)
        .cast_only_if(&DURING)
        .abilities(&[Ability::spell().effect(&GAIN)])];
    static OTHER: &[Face] = &[Face::EMPTY
        .types(Types::CREATURE)
        .cast_only_if(&Condition::CAST_ANOTHER_SPELL_THIS_TURN)];
    static GREEN: &[Face] = &[Face::EMPTY
        .types(Types::CREATURE)
        .cast_only_if(&Condition::CastAnother(&Filter::Colors(Colors::GREEN)))];
    assert_eq!(
        render(&card("Test", FACES)),
        "Cast this spell only during the declare attackers step.\nYou gain 1 life."
    );
    assert_eq!(
        render(&card("Test", OTHER)),
        "Cast this spell only if you've cast another spell this turn."
    );
    assert_eq!(
        render(&card("Test", GREEN)),
        "Cast this spell only if you've cast another green spell this turn."
    );
}
