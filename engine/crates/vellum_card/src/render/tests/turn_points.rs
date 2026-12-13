use crate::effect::{Condition, Players, TurnPoint};
use crate::prelude::{Ability, Cost, Effect, gain_life, you};
use crate::render::render_ability;
use crate::trigger::Trigger;
use crate::{Filter, TurnPhase, TurnStep, Types};

static GAIN: Effect = gain_life(you(), 1);

const fn at(turn: Option<Players>, point: TurnPoint) -> Condition {
    Condition::During { turn, point }
}

/// Each condition of "Activate only [when].", as Oracle text says it: Augur il-Vec, Alaborn
/// Veteran, Heart Wolf and the casting conditions of Defiant Stand-shaped spells.
#[test]
fn an_activation_only_during_a_point_in_the_turn_renders_its_oracle_phrase() {
    static ROWS: [(Condition, &str); 9] = [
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
