use vellum_engine::Choice;

use super::*;

fn three_million_goldfish_settings() -> Settings {
    Settings {
        work: 3_000_000,
        ..goldfish_settings()
    }
}

/// Seed 0 on game turn 2: at 17 life after fetching Underground Sea, P0 holds two Flow States,
/// Lotus Petal, Dark Ritual and Misty Rainforest. When P1 passes with an empty stack, no line
/// can spend Dark Ritual's temporary mana before it empties, so the agent must pass.
#[test]
fn goldfish_preserves_dark_ritual_on_idle_opponent_turn() {
    const HAND: [&str; 5] = [
        FLOW_STATE,
        FLOW_STATE,
        LOTUS_PETAL,
        DARK_RITUAL,
        MISTY_RAINFOREST,
    ];
    const OUT: [&str; 1] = [UNDERGROUND_SEA];
    const GRAVE: [&str; 1] = [POLLUTED_DELTA];
    let mut owned = HAND.to_vec();
    owned.extend(OUT);
    owned.extend(GRAVE);
    let library: &'static [&'static str] = rest_of(LEGACY_DOOMSDAY, &owned).leak();

    for step in [TurnStep::PrecombatMain, TurnStep::End] {
        let scenario = Scenario::new("Seed 0 turn 2 Dark Ritual with idle opponent")
            .at(2, P1, step)
            .life(P0, 17)
            .battlefield(P0, &OUT)
            .hand(P0, &HAND)
            .graveyard(P0, &GRAVE)
            .library(P0, library)
            .library(P1, &[ISLAND; 48]);
        let mut live = Live::new(&CARDS, &scenario).unwrap();
        let Step::Decide(d) = live.position(THEM.passes()).unwrap() else {
            panic!("P0 has priority after P1 passes");
        };
        assert_eq!(d.decider, P0);
        assert_eq!(d.len(), 2, "P0 can only pass or cast Dark Ritual");
        let t = live.table();
        let obs = observe_of(&live);
        assert!(
            matches!(d.candidates.option(Choice(1)), Some(Opt::Cast { slot, .. })
                if live.state().definition_name(t, slot) == DARK_RITUAL),
            "second option should be casting Dark Ritual"
        );

        let policy = RolloutPolicy::with_rules(t, Knowledge::Tuned, goals());
        assert_eq!(
            d.candidates.option(policy.choose(t, obs, &d)),
            Some(Opt::Pass),
            "rollout policy must preserve Dark Ritual in {step:?}"
        );

        let mut agent = LongSearch::<Small>::new(t, three_million_goldfish_settings(), 0);
        let choice = agent.choose(obs, &d, AgentDecision(0));
        assert_eq!(
            d.candidates.option(choice),
            Some(Opt::Pass),
            "search must preserve Dark Ritual in {step:?}"
        );
    }
}

/// With an empty stack, Lion's Eye Diamond in play, and Daze and Dark Ritual in hand, no line
/// can spend the temporary mana from either the artifact or the ritual before it empties.
#[test]
fn goldfish_preserves_lions_eye_diamond_on_empty_stack() {
    const HAND: [&str; 2] = [DAZE, DARK_RITUAL];
    const OUT: [&str; 2] = [UNDERGROUND_SEA, LIONS_EYE_DIAMOND];
    let mut owned = HAND.to_vec();
    owned.extend(OUT);
    let library: &'static [&'static str] = rest_of(LEGACY_DOOMSDAY, &owned).leak();

    for step in [TurnStep::PrecombatMain, TurnStep::End] {
        let scenario = Scenario::new("Lion's Eye Diamond with empty stack and no mana sink")
            .at(4, P1, step)
            .battlefield(P0, &OUT)
            .hand(P0, &HAND)
            .library(P0, library)
            .library(P1, &[ISLAND; 48]);
        let mut live = Live::new(&CARDS, &scenario).unwrap();
        let Step::Decide(d) = live.position(THEM.passes()).unwrap() else {
            panic!("P0 has priority after P1 passes");
        };
        assert_eq!(d.decider, P0);
        let t = live.table();
        let obs = observe_of(&live);
        assert!(
            (0..d.len()).any(|i| matches!(
                d.candidates.option(Choice::at(i)),
                Some(Opt::Activate { slot, .. })
                    if live.state().definition_name(t, slot) == LIONS_EYE_DIAMOND
            )),
            "Lion's Eye Diamond activation must be offered"
        );

        let policy = RolloutPolicy::with_rules(t, Knowledge::Tuned, goals());
        assert_eq!(
            d.candidates.option(policy.choose(t, obs, &d)),
            Some(Opt::Pass),
            "rollout policy must preserve Lion's Eye Diamond in {step:?}"
        );

        let mut agent = LongSearch::<Small>::new(t, three_million_goldfish_settings(), 0);
        let choice = agent.choose(obs, &d, AgentDecision(0));
        assert_eq!(
            d.candidates.option(choice),
            Some(Opt::Pass),
            "search must preserve Lion's Eye Diamond in {step:?}"
        );
    }
}

/// Control: when Dark Ritual pays for a spell that needs the temporary mana, the agent casts
/// Dark Ritual and follows up with the spell.
#[test]
fn goldfish_spends_dark_ritual_for_a_spell_that_needs_it() {
    const HAND: [&str; 3] = [DARK_RITUAL, DOOMSDAY, STREET_WRAITH];
    const OUT: [&str; 1] = [UNDERGROUND_SEA];
    let mut owned = HAND.to_vec();
    owned.extend(OUT);
    let scenario = Scenario::new("Dark Ritual pays for Doomsday off one Underground Sea")
        .at(3, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &OUT)
        .hand(P0, &HAND)
        .library(P0, rest_of(LEGACY_DOOMSDAY, &owned).leak())
        .library(P1, &[ISLAND; 48]);
    let mut live = Live::new(&CARDS, &scenario).unwrap();
    let Step::Decide(d) = live.position(ME.casts(DARK_RITUAL)).unwrap() else {
        panic!("P0 has priority");
    };
    let t = live.table();
    let obs = observe_of(&live);
    let mut agent = LongSearch::<Small>::new(t, three_million_goldfish_settings(), 0);
    let choice = agent.choose(obs, &d, AgentDecision(0));
    assert!(
        matches!(
            d.candidates.option(choice),
            Some(Opt::Cast { slot, .. }) if live.state().definition_name(t, slot) == DARK_RITUAL
        ),
        "expected Dark Ritual to pay for Doomsday, got {:?}",
        d.candidates.option(choice)
    );
}
