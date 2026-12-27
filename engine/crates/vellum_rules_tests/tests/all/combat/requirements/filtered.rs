//! The solver and independent enumeration must offer the same choices when one flier
//! suffices, even with a second requirement or a restriction on another attacker.

use super::{
    Ability, CARDS, Candidates, CardDef, Decklist, Face, Filter, Format, Game, GameTable, Governed,
    Keywords, Objects, Opt, Players, RuleChange, Types, When, ask_for_blocks, check_seeded_boards,
    combat, options, permanents, verify_all_paths,
};

pub(super) static NEEDS_FLIER: CardDef = vellum_card::definition::card(
    "NeedsFlier",
    &[Face {
        types: Types::CREATURE,
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        abilities: &[Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::RequireBlock {
                attackers: Objects::This,
                blockers: &permanents(Filter::Keywords(Keywords::FLYING)),
            },
            when: When::AsUsual,
        })],
        ..Face::EMPTY
    }],
);

#[test]
fn one_matching_blocker_suffices() {
    check_seeded_boards(
        &[
            "Vanilla",
            "NeedsFlier",
            "Flier",
            "Lured",
            "Menace",
            "ShyFlier",
            "Prey",
            "Guard",
        ],
        3,
    );
}

#[test]
fn a_blocker_restricted_to_fliers_cannot_block_a_ground_attacker() {
    let deck: &Decklist = &[(1, "FlierGuard"), (1, "Flier"), (12, "Vanilla")];
    let t = GameTable::new(Format::CONSTRUCTED, &CARDS, [deck, deck]).unwrap();
    let mut g = Game::with_table(t.clone(), 1);
    let ground = g.put(g.attacker, "Vanilla");
    g.put(g.defender(), "FlierGuard");
    ask_for_blocks(&mut g, &[ground]);
    verify_all_paths(&g.s, &g.t);
    let picks = options(&combat::block_decision(&g.s, &g.t, None).unwrap());
    assert_eq!(picks, [Opt::Done]);

    let mut g = Game::with_table(t, 1);
    let ground = g.put(g.attacker, "Vanilla");
    let flier = g.put(g.attacker, "Flier");
    let guard = g.put(g.defender(), "FlierGuard");
    ask_for_blocks(&mut g, &[ground, flier]);
    verify_all_paths(&g.s, &g.t);
    let picks = options(&combat::block_decision(&g.s, &g.t, None).unwrap());
    assert_eq!(picks, [Opt::Done, Opt::Block(guard)]);
    let aim = combat::block_decision(&g.s, &g.t, Some(guard)).unwrap();
    let Candidates::Objects(targets) = aim.candidates else {
        panic!("expected block targets");
    };
    assert_eq!(targets.count(), 1);
    assert!(targets.contains(flier));
}
