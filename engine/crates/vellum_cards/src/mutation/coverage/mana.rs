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
