//! Which of several creatures' damage a shield or a redirection applies to, played as scenarios here
//! instead of in the cards' files. `card diverge` records an oracle that is wrong only when the other
//! oracle passes, and here neither does.
//!
//! The player dealt the damage, or the controller of the permanent, chooses (see [CR 615.7]). `XMage`
//! applies each effect to the damage it deals first and asks nothing. For Circle of Solace, Forge
//! prevents the damage of every attacker of the chosen type. For Outrider en-Kor, Forge asks for the
//! source as it should, but its harness can't answer that with the number that Vellum asks for.
//!
//! [CR 615.7]: https://yawgatog.com/resources/magic-rules/#R6157

use vellum_cards::CARDS;
use vellum_cards::names::{
    CIRCLE_OF_SOLACE, GOBLIN_PIKER, HILL_GIANT, MONSS_GOBLIN_RAIDERS, OUTRIDER_EN_KOR, PLAINS,
    SCATHE_ZOMBIES, WHITE_KNIGHT,
};
use vellum_engine::DecisionKind;
use vellum_scenario::Scenario;
use vellum_scenario::prelude::{ME, P0, P1, Resolve, THEM, TurnStep, advance_to};

/// The 1/1 and the 2/1 attack, and the damage of `$prevented` is prevented, which leaves `$life`.
macro_rules! attacked_by_two_goblins {
    ($prevented:expr, $life:expr) => {
        Scenario::new("You choose which of two attackers of the chosen type it prevents")
            .battlefield(P0, &[PLAINS; 6])
            .hand(P0, &[CIRCLE_OF_SOLACE])
            .battlefield(P1, &[MONSS_GOBLIN_RAIDERS, GOBLIN_PIKER])
            .actions(&[
                ME.casts(CIRCLE_OF_SOLACE),
                Resolve,
                ME.chooses_named("Goblin"),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                ME.activates(CIRCLE_OF_SOLACE, 1),
                THEM.attacks_with(MONSS_GOBLIN_RAIDERS),
                THEM.attacks_with(GOBLIN_PIKER),
                ME.picks($prevented),
                advance_to(2, TurnStep::PostcombatMain),
                ME.life($life),
            ])
    };
}

#[test]
fn circle_of_solace_prevents_the_damage_of_the_attacker_its_player_chooses() {
    const SMALLER: Scenario = attacked_by_two_goblins!(MONSS_GOBLIN_RAIDERS, 18);
    const LARGER: Scenario = attacked_by_two_goblins!(GOBLIN_PIKER, 19);
    for scenario in [&SMALLER, &LARGER] {
        vellum_scenario::run(&CARDS, scenario).unwrap_or_else(|e| panic!("{e}"));
    }
}

/// Outrider en-Kor's ruling: "If Outrider en-Kor's ability has resolved more than once that turn, you
/// may choose a different source for each redirection effect." The first takes 1 of the Hill Giant's
/// damage. The second takes none of the rest of that, and so the Scathe Zombies', which the White
/// Knight has protection from. Both creatures live.
#[test]
fn each_redirection_of_outrider_en_kor_may_take_the_damage_of_another_blocker() {
    const BLOCKED: Scenario = Scenario::new("Each redirection applies to the blocker you choose")
        .battlefield(P0, &[OUTRIDER_EN_KOR, WHITE_KNIGHT])
        .battlefield(P1, &[HILL_GIANT, SCATHE_ZOMBIES])
        .actions(&[
            ME.activates(OUTRIDER_EN_KOR, 1),
            ME.targets(WHITE_KNIGHT),
            Resolve,
            ME.activates(OUTRIDER_EN_KOR, 1),
            ME.targets(WHITE_KNIGHT),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(OUTRIDER_EN_KOR),
            ME.done_attacking(),
            ME.passes(),
            THEM.chooses(DecisionKind::Blocker, HILL_GIANT),
            THEM.chooses(DecisionKind::Blocker, SCATHE_ZOMBIES),
            ME.chooses(DecisionKind::TriggerOrder, OUTRIDER_EN_KOR),
            Resolve,
            Resolve,
            ME.passes(),
            ME.chooses(DecisionKind::DamageDivision, HILL_GIANT),
            ME.chooses_number(1),
            ME.chooses_number(0),
            advance_to(1, TurnStep::PostcombatMain),
            ME.controls(OUTRIDER_EN_KOR, 1),
            ME.controls(WHITE_KNIGHT, 1),
        ]);
    vellum_scenario::run(&CARDS, &BLOCKED).unwrap_or_else(|e| panic!("{e}"));
}
