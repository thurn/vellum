//! Payment with mana abilities whose amount or cost changes.

use vellum_card::{CardDef, ManaColor, ManaSet};
use vellum_engine::DecisionKind;
use vellum_scenario::{P0, Scenario};
use vellum_scenario_types::{ME, Resolve, stack};

use super::super::{cards_with_mutant, mutants, result};
use super::Kind;
use crate::{CARDS, names, props};

fn amount_neighbour(def: &'static CardDef, amount: u8) -> &'static CardDef {
    let name = format!("amount {amount}");
    let changed = mutants(def)
        .into_iter()
        .find(|m| m.kind == Kind::ManaProduct && m.neighbour == name)
        .expect("an amount neighbour")
        .def;
    let before = &def.faces[0].abilities[0];
    let after = &changed.faces[0].abilities[0];
    assert_eq!(after.cost(), before.cost());
    assert_eq!(after.zones(), before.zones());
    assert_eq!(after.produces(), ManaSet::any_color(amount));
    changed
}

#[test]
fn mana_amount_neighbours_pay_in_one_chosen_color() {
    const CAST: Scenario = Scenario::new("One activation pays {1}{U} but cannot pay {U}{B}")
        .battlefield(P0, &[names::BIRDS_OF_PARADISE])
        .hand(P0, &[names::BALEFUL_STRIX, props::VANILLA.card])
        .actions(&[
            // Pass or cast the blue spell. The Strix needs two different colors.
            ME.deciding(DecisionKind::Priority, 2),
            ME.casts(props::VANILLA.card),
            ME.tapped(names::BIRDS_OF_PARADISE, 1),
        ]);
    const SURPLUS: Scenario = CAST.actions(&[
        ME.deciding(DecisionKind::Priority, 2),
        ME.casts(props::VANILLA.card),
        stack(1),
        ME.mana(ManaColor::Blue, 1),
        Resolve,
    ]);
    let birds = CARDS.get(names::BIRDS_OF_PARADISE).unwrap();
    let two = amount_neighbour(birds, 2);
    result(cards_with_mutant(two), &CAST).unwrap();
    let three = amount_neighbour(two, 3);
    result(cards_with_mutant(three), &SURPLUS).unwrap();
}

#[test]
fn mana_cost_neighbours_require_a_payable_activation() {
    const CAST: Scenario = Scenario::new("Sacrifice the source and keep the unspent white mana")
        .battlefield(P0, &[names::BIRDS_OF_PARADISE])
        .hand(P0, &[props::ARTIFACT.card])
        .actions(&[
            ME.casts(props::ARTIFACT.card),
            ME.controls(names::BIRDS_OF_PARADISE, 0),
            stack(1),
            ME.mana(ManaColor::White, 1),
            Resolve,
        ]);
    let birds = CARDS.get(names::BIRDS_OF_PARADISE).unwrap();
    let changes: Vec<_> = mutants(birds)
        .into_iter()
        .filter(|m| m.kind == Kind::CostPart)
        .collect();
    // Sacrificing instead of tapping is playable. Removing the only cost is not.
    assert_eq!(changes.len(), 1);
    assert_eq!(changes[0].neighbour, "part 0 sacrifice");
    let source = amount_neighbour(changes[0].def, 2);
    result(cards_with_mutant(source), &CAST).unwrap();
}

#[test]
fn a_transformed_granter_supplies_its_back_face_mana_ability() {
    use vellum_card::Face;
    use vellum_scenario::Permanent;

    const CAST: Scenario = Scenario::new("The transformed creature taps for white")
        .permanents(
            P0,
            &[Permanent::new(names::DELVER_OF_SECRETS).transformed()],
        )
        .hand(P0, &[props::ARTIFACT.card])
        .actions(&[
            ME.casts(props::ARTIFACT.card),
            ME.tapped("Insectile Aberration", 1),
        ]);
    // Put the Rite's grant on the back face of a transforming creature. Its
    // front face has no grants, so resolving the index there cannot pay {W}.
    let original = CARDS.get(names::DELVER_OF_SECRETS).unwrap();
    let rite = CARDS.get(names::CRYPTOLITH_RITE).unwrap().front();
    let faces = Vec::leak(vec![
        Face {
            ..original.faces[0]
        },
        Face {
            abilities: rite.abilities,
            grants: rite.grants,
            ..original.faces[1]
        },
    ]);
    let changed = Box::leak(Box::new(CardDef { faces, ..*original }));
    result(cards_with_mutant(changed), &CAST).unwrap();
}

#[test]
fn a_suspend_counter_neighbour_plays_from_exile() {
    use vellum_engine::Zone;

    const SUSPEND: Scenario = Scenario::new("Suspend a card with a different counter")
        .hand(P0, &[names::LIVING_END])
        .battlefield(P0, &[names::SWAMP; 4])
        .actions(&[
            ME.activates(names::LIVING_END, 0),
            ME.has(Zone::Exile, names::LIVING_END, 1),
        ]);
    let card = CARDS.get(names::LIVING_END).unwrap();
    let counter = mutants(card)
        .into_iter()
        .find(|m| m.kind == Kind::PlacedCounter && m.node == "ability 0, step 1")
        .expect("the kind of counter placed in exile has a neighbour");
    result(cards_with_mutant(counter.def), &SUSPEND).unwrap();
}

#[test]
fn generated_payments_distinguish_granted_counted_and_back_face_mana() {
    use super::super::{Seen, expected, killed_as};
    use super::{assert_no_generated_survivors, generated_for};

    assert_no_generated_survivors(&[
        (names::BARKCHANNEL_PATHWAY, Kind::ManaProduct),
        (names::CHROMATIC_LANTERN, Kind::ManaProduct),
        (names::GAEAS_CRADLE, Kind::ManaProduct),
        (names::CABAL_COFFERS, Kind::ManaProduct),
    ]);

    // Check just the payments that depend on the source, even if another
    // scenario also reveals the change by activating it at priority.
    for (card, label, node) in [
        (
            names::BARKCHANNEL_PATHWAY,
            "spend Blue mana on the battlefield transformed",
            "Tidechannel Pathway",
        ),
        (
            names::CHROMATIC_LANTERN,
            "spend White mana from the recipient",
            "granted ability",
        ),
        (
            names::GAEAS_CRADLE,
            "spend mana from ability 0 with",
            "ability 0",
        ),
        (
            names::CABAL_COFFERS,
            "spend mana from ability 0 with",
            "ability 0",
        ),
    ] {
        let scenarios: Vec<_> = generated_for(card)
            .filter(|s| s.name.contains(label))
            .collect();
        let baseline = expected(scenarios.clone());
        assert!(!baseline.is_empty(), "{card} needs a payment");
        assert_eq!(baseline.len(), scenarios.len(), "{card} must replay");
        let changes: Vec<_> = mutants(CARDS.get(card).unwrap())
            .into_iter()
            .filter(|m| m.kind == Kind::ManaProduct && m.node.contains(node))
            .collect();
        assert!(!changes.is_empty(), "{card} needs a product mutant");
        for m in changes {
            assert!(
                killed_as(m.def, &baseline, Seen::ByOracles),
                "{card}: {}: {}",
                m.node,
                m.neighbour
            );
        }
    }
}

#[test]
fn counted_mana_leaves_the_unspent_amount_in_the_snapshot() {
    use vellum_scenario::{Assertion, outcome};

    // The Cradle stays on the battlefield as the only source. With one
    // creature it makes exactly {G}. With two it leaves {G} after the cast.
    let mut remaining = Vec::new();
    for scenario in super::generated_for(names::GAEAS_CRADLE)
        .filter(|s| s.name.contains("spend mana from ability 0 with"))
    {
        let snapshot = outcome(&CARDS, scenario).unwrap();
        remaining.extend(snapshot.iter().filter_map(|fact| match fact {
            Assertion::ManaPool { player, amounts } if *player == P0 => {
                Some(amounts[ManaColor::Green.index()])
            }
            _ => None,
        }));
    }
    remaining.sort_unstable();
    assert_eq!(remaining, [0, 1]);
}

#[test]
fn counted_mana_includes_each_copy_and_excludes_other_artifacts() {
    use vellum_card::Types;
    use vellum_scenario::{Assertion, outcome};

    let def = CARDS.get(names::POWERSTONE_SHARD).unwrap();
    let mut results = Vec::new();
    for scenario in crate::derive::of_card(def) {
        let board = scenario.setup.players[P0.index()].permanents;
        if !board.iter().any(|p| {
            p.card != def.name
                && p.tapped
                && CARDS
                    .get(p.card)
                    .is_some_and(|card| card.face(p.face).types.contains(Types::ARTIFACT))
        }) {
            continue;
        }
        let copies = board.iter().filter(|p| p.card == def.name).count();
        for fact in outcome(&CARDS, scenario).unwrap() {
            if let Assertion::ManaPool { player, amounts } = fact
                && player == P0
            {
                results.push((copies, amounts[ManaColor::Colorless.index()]));
            }
        }
    }
    assert!(results.contains(&(1, 1)), "{results:?}");
    assert!(results.contains(&(2, 2)), "{results:?}");
}

/// The `{T}` of "{1}, {T}, Sacrifice this artifact: Add one mana of any color" can be neither
/// left out nor replaced alone, since no such mana ability can be paid, so its neighbour untaps.
/// Captivating Cave's "{1}, {T}: Add one mana of any color" can be paid without its `{T}`.
#[test]
fn a_tap_beside_a_mana_price_has_a_playable_neighbour() {
    use super::super::neighbours::{self, unmutated};

    for (card, neighbour) in [
        ("Golden Egg", " untap"),
        ("Chromatic Star", " untap"),
        ("Captivating Cave", "drop part 0"),
    ] {
        let def = CARDS.get(card).expect("the card has a definition");
        assert!(
            !unmutated(def)
                .iter()
                .any(|node| node.contains("CostPart::")),
            "{card}: {:?}",
            unmutated(def)
        );
        assert!(
            neighbours::mutants(def)
                .iter()
                .any(|m| m.kind == Kind::CostPart && m.neighbour.ends_with(neighbour)),
            "{card}: no neighbour{neighbour}"
        );
        super::assert_no_generated_survivors(&[(card, Kind::CostPart)]);
    }
}

/// Tokens that enter attacking are told from tokens that only enter tapped, on a card whose
/// text says "attacking" without naming a player.
#[test]
fn tokens_that_attack_no_one_are_told_apart() {
    use super::super::neighbours::{self, unmutated};

    let def = CARDS.get("Hero of Bladehold").expect("the card is defined");
    assert!(
        !unmutated(def)
            .iter()
            .any(|node| node.ends_with("Players::EachOpponent"))
    );
    assert!(
        neighbours::mutants(def)
            .iter()
            .any(|m| m.kind == Kind::EffectPlayers && m.neighbour == "attacking no one")
    );
    super::assert_no_generated_survivors(&[("Hero of Bladehold", Kind::EffectPlayers)]);
}

/// A Treasure made by an event that no recipe for tokens reaches (a creature dying, damage to a
/// player), and mana of a color chosen as the source entered or taken from a commander.
#[test]
fn generated_plays_spend_created_chosen_and_commander_mana() {
    super::assert_no_generated_survivors(&[
        ("Vaan, Street Thief", Kind::ManaProduct),
        ("Vaan, Street Thief", Kind::CostPart),
        ("Hullbreacher", Kind::ManaProduct),
        ("Hullbreacher", Kind::CostPart),
        ("Heraldic Banner", Kind::ManaProduct),
        ("Heraldic Banner", Kind::CostPart),
        ("Coldsteel Heart", Kind::ManaProduct),
        ("Arcane Signet", Kind::ManaProduct),
        ("Arcane Signet", Kind::CostPart),
    ]);
}
