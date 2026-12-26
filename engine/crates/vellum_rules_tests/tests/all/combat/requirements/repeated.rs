//! Equal requirements still count separately under CR 509.1c.

use super::{
    Ability, Candidates, CardDef, CardTable, Decklist, Face, Format, Game, GameTable, Keywords,
    LURED, MUST_BLOCK, Types, VANILLA, ask_for_blocks, combat, verify_all_paths,
};

rule_card!(
    TWICE_LURED,
    "TwiceLured",
    Keywords::NONE,
    &[
        Ability::rule_change(&MUST_BLOCK),
        Ability::rule_change(&MUST_BLOCK),
    ]
);

rule_card!(
    FIFTEEN_LURES,
    "FifteenLures",
    Keywords::NONE,
    &[Ability::rule_change(&MUST_BLOCK); 15]
);
rule_card!(
    SIXTEEN_LURES,
    "SixteenLures",
    Keywords::NONE,
    &[Ability::rule_change(&MUST_BLOCK); 16]
);

static CARDS: CardTable = CardTable::new(&[
    &TWICE_LURED,
    &LURED,
    &VANILLA,
    &FIFTEEN_LURES,
    &SIXTEEN_LURES,
]);

#[test]
fn a_blocker_must_obey_both_equal_requirements_if_able() {
    let deck: &Decklist = &[(1, "TwiceLured"), (1, "Lured"), (12, "Vanilla")];
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [deck, deck]).unwrap();
    let mut g = Game::with_table(t, 1);
    let twice_lured = g.put(g.attacker, "TwiceLured");
    let lured = g.put(g.attacker, "Lured");
    let blocker = g.put(g.defender(), "Vanilla");
    ask_for_blocks(&mut g, &[twice_lured, lured]);
    verify_all_paths(&g.s, &g.t);

    let aim = combat::block_decision(&g.s, &g.t, Some(blocker)).unwrap();
    let Candidates::Objects(targets) = aim.candidates else {
        panic!("expected block targets");
    };
    assert_eq!(targets.count(), 1);
    assert!(targets.contains(twice_lured));
}

#[test]
fn a_blocker_must_choose_the_higher_score_above_255() {
    let deck: &Decklist = &[(1, "FifteenLures"), (1, "SixteenLures"), (20, "Vanilla")];
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [deck, deck]).unwrap();
    let mut g = Game::with_table(t, 1);
    let fifteen = g.put(g.attacker, "FifteenLures");
    let sixteen = g.put(g.attacker, "SixteenLures");
    let blocker = g.put(g.defender(), "Vanilla");
    for _ in 1..16 {
        g.put(g.defender(), "Vanilla");
    }
    ask_for_blocks(&mut g, &[fifteen, sixteen]);

    // All sixteen blockers on the second attacker obey 256. One on the first obeys 255.
    let aim = combat::block_decision(&g.s, &g.t, Some(blocker)).unwrap();
    let Candidates::Objects(targets) = aim.candidates else {
        panic!("expected block targets");
    };
    assert_eq!(targets.count(), 1);
    assert!(targets.contains(sixteen));
}
