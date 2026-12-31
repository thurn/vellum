//! Starting positions for competing uses of a mana source, searched by `just exhaust`.
//!
//! Covers two classes of payment interaction without modifying the oracle corpus:
//! - Lands with both a `{T}` mana ability and a `{T}, Sacrifice` ability producing two of one
//!   color, paired with a tapped land that grants another basic land type (plus a control without
//!   it) and a spell costing two of the sacrifice color.
//! - Spells with a single-colored-mana `WebSlinging` alternative cost, paired with a tapped
//!   `{2}, {Q}` mana creature (directly and borrowed via a graveyard ability lender) with and
//!   without a second tapped vanilla creature to return.
//! - Spells with convoke beside a mana ability that sacrifices a creature, where one creature can't
//!   do both, nor be sacrificed again for the spell's additional cost.

use std::sync::OnceLock;

use vellum_card::{
    AbilityKind, CardDef, CastingOption, CostAction, CostKeyword, CostPart, Filter, Lends,
    LentFrom, ManaColor, ManaCost, Modification, Objects, Subtype, SubtypeWord, Types,
};
use vellum_cards::{CARDS, names};
use vellum_engine::Zone;
use vellum_scenario::{P0, Permanent, Scenario};

const COLORS: [ManaColor; 5] = [
    ManaColor::White,
    ManaColor::Blue,
    ManaColor::Black,
    ManaColor::Red,
    ManaColor::Green,
];

fn leak_slice<T>(items: Vec<T>) -> &'static [T] {
    Box::leak(items.into_boxed_slice())
}

fn leak_str(text: String) -> &'static str {
    Box::leak(text.into_boxed_str())
}

/// Action-free starting positions for competing mana-source uses, grouped by the card whose
/// abilities or alternate cost they exercise.
pub(super) fn scenarios() -> &'static [(&'static str, &'static [Scenario])] {
    static ALL: OnceLock<Vec<(&'static str, &'static [Scenario])>> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut by_card: Vec<(&'static str, Vec<Scenario>)> = Vec::new();
        let mut push = |card: &'static str, scenario: Scenario| {
            if let Some((_, list)) = by_card.iter_mut().find(|(name, _)| *name == card) {
                list.push(scenario);
            } else {
                by_card.push((card, vec![scenario]));
            }
        };

        for (card, scenario) in tap_and_sacrifice_land_scenarios() {
            push(card, scenario);
        }
        for (card, scenario) in web_slinging_untap_scenarios() {
            push(card, scenario);
        }
        for &(card, scenario) in CONVOKE_BESIDE_SACRIFICE {
            push(card, scenario);
        }

        by_card
            .into_iter()
            .map(|(card, list)| (card, leak_slice(list)))
            .collect()
    })
}

/// Caetus, Sea Tyrant of Segovia, which gives noncreature spells convoke.
const CAETUS: Permanent = Permanent::new(names::INVASION_OF_SEGOVIA).transformed();
const LIONS: Permanent = Permanent::new(names::SAVANNAH_LIONS);
const BEARS: Permanent = Permanent::new(names::GRIZZLY_BEARS);
const SWAMP: Permanent = Permanent::new(names::SWAMP);
const TOWER: Permanent = Permanent::new(names::PHYREXIAN_TOWER);

/// Convoke beside a mana ability that sacrifices a creature. Every spell offered must stay payable
/// whatever its caster answers.
const CONVOKE_BESIDE_SACRIFICE: &[(&str, Scenario)] = &[
    (
        names::HARROWING_JOURNEY,
        Scenario::new("payment: a tapped creature for the Tower beside three that convoke")
            .permanents(P0, &[CAETUS, LIONS.tapped(), BEARS, BEARS, TOWER])
            .hand(P0, &[names::HARROWING_JOURNEY]),
    ),
    (
        names::HARROWING_JOURNEY,
        Scenario::new("payment: four untapped creatures share the Tower and convoke")
            .permanents(P0, &[CAETUS, LIONS, BEARS, BEARS, TOWER])
            .hand(P0, &[names::HARROWING_JOURNEY]),
    ),
    (
        names::HARROWING_JOURNEY,
        Scenario::new("payment: Phyrexian Altar takes one of two creatures that convoke")
            .permanents(
                P0,
                &[
                    CAETUS,
                    LIONS,
                    BEARS,
                    SWAMP,
                    SWAMP,
                    Permanent::new(names::PHYREXIAN_ALTAR),
                ],
            )
            .hand(P0, &[names::HARROWING_JOURNEY]),
    ),
    (
        names::HARROWING_JOURNEY,
        Scenario::new("payment: a creature that makes mana convokes or goes to the Tower")
            .permanents(
                P0,
                &[
                    CAETUS,
                    Permanent::new(names::LLANOWAR_ELVES),
                    LIONS,
                    SWAMP,
                    TOWER,
                ],
            )
            .hand(P0, &[names::HARROWING_JOURNEY]),
    ),
    (
        names::ELIMINATE_THE_COMPETITION,
        Scenario::new("payment: X creatures beside the Tower and convoke")
            .permanents(P0, &[CAETUS, LIONS, BEARS, SWAMP, SWAMP, SWAMP, TOWER])
            .hand(P0, &[names::ELIMINATE_THE_COMPETITION]),
    ),
    (
        names::ELIMINATE_THE_COMPETITION,
        Scenario::new("payment: X creatures beside convoke with Swamps for all of the mana")
            .permanents(
                P0,
                &[CAETUS, LIONS, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, TOWER],
            )
            .hand(P0, &[names::ELIMINATE_THE_COMPETITION]),
    ),
];

/// A single colored mana bit from `colors`, or `None` if it is empty, colorless, or multi-color.
fn single_color_bit(colors: u8) -> Option<ManaColor> {
    let colored = colors & 0b1_1111;
    if colors != colored || colored.count_ones() != 1 {
        return None;
    }
    COLORS
        .into_iter()
        .find(|&color| colored == (1 << color.index()))
}

/// The single colored mana in `cost`, if `cost` has no generic, X, colorless, or hybrid symbols.
fn single_colored_mana(cost: ManaCost) -> Option<ManaColor> {
    if cost.generic != 0 || cost.x != 0 || !cost.hybrid.is_empty() || cost.symbols[5] != 0 {
        return None;
    }
    let mut found = None;
    for color in COLORS {
        match cost.symbols[color.index()] {
            0 => {}
            1 if found.is_none() => found = Some(color),
            _ => return None,
        }
    }
    found
}

/// Whether `def` is a land with both a simple `{T}` mana ability and a `{T}, Sacrifice` mana
/// ability producing two mana of one color; returns that sacrifice color.
fn tap_and_sacrifice_land_color(def: &CardDef) -> Option<ManaColor> {
    let face = def.front();
    if !face.types.contains(Types::LAND) {
        return None;
    }
    let has_simple_tap = face.abilities.iter().any(|a| {
        a.kind() == AbilityKind::Mana
            && a.condition().is_none()
            && a.cost().mana.is_empty()
            && a.cost().parts() == [CostPart::This(CostAction::Tap)]
            && a.produces().amount == 1
            && a.produces().colors != 0
    });
    if !has_simple_tap {
        return None;
    }
    face.abilities.iter().find_map(|a| {
        let parts = a.cost().parts();
        let is_tap_and_sac = parts.len() == 2
            && parts.contains(&CostPart::This(CostAction::Tap))
            && parts.contains(&CostPart::This(CostAction::Sacrifice));
        if a.kind() == AbilityKind::Mana
            && a.condition().is_none()
            && a.cost().mana.is_empty()
            && is_tap_and_sac
            && a.produces().amount == 2
        {
            single_color_bit(a.produces().colors)
        } else {
            None
        }
    })
}

fn basic_subtype_word_color(word: SubtypeWord) -> Option<ManaColor> {
    const BASICS: [(Subtype, ManaColor); 5] = [
        (Subtype::Plains, ManaColor::White),
        (Subtype::Island, ManaColor::Blue),
        (Subtype::Swamp, ManaColor::Black),
        (Subtype::Mountain, ManaColor::Red),
        (Subtype::Forest, ManaColor::Green),
    ];
    BASICS
        .into_iter()
        .find(|&(subtype, _)| word == SubtypeWord::new(subtype))
        .map(|(_, color)| color)
}

/// Finds a land in `CARDS` that grants all lands a basic land type of a color other than `avoid`.
fn type_granting_land(avoid: ManaColor) -> Option<&'static str> {
    let matches = |def: &CardDef| {
        let face = def.front();
        face.types.contains(Types::LAND)
            && face.abilities.iter().any(|a| {
                a.layer().is_some_and(|layer| {
                    layer.condition.is_none()
                        && matches!(
                            layer.affected,
                            Objects::All {
                                zone: Zone::Battlefield,
                                filter: Filter::Types(Types::LAND),
                            }
                        )
                        && layer.modifications.iter().any(|m| match *m {
                            Modification::AddSubtypeWord(word) => {
                                basic_subtype_word_color(word).is_some_and(|c| c != avoid)
                            }
                            _ => false,
                        })
                })
            })
    };
    CARDS
        .cards()
        .iter()
        .copied()
        .find(|&def| def.name == names::YAVIMAYA_CRADLE_OF_GROWTH && matches(def))
        .or_else(|| CARDS.cards().iter().copied().find(|&def| matches(def)))
        .map(|def| def.name)
}

/// Finds a non-targeting creature spell in `CARDS` costing exactly two mana of `color`.
fn double_color_spell(color: ManaColor) -> Option<&'static str> {
    let mut symbols = [0u8; 6];
    symbols[color.index()] = 2;
    let target_cost = ManaCost::new(0, symbols);
    let matches = |def: &CardDef| {
        let face = def.front();
        def.faces.len() == 1
            && face.types.contains(Types::CREATURE)
            && face.cost == target_cost
            && face.casting.is_empty()
            && face
                .abilities
                .iter()
                .all(|a| a.kind() != AbilityKind::Spell || a.targets().is_empty())
    };
    CARDS
        .cards()
        .iter()
        .copied()
        .find(|&def| def.name == names::LORD_OF_ATLANTIS && matches(def))
        .or_else(|| CARDS.cards().iter().copied().find(|&def| matches(def)))
        .map(|def| def.name)
}

fn tap_and_sacrifice_land_scenarios() -> Vec<(&'static str, Scenario)> {
    let mut by_color: [Vec<&'static CardDef>; 5] = std::array::from_fn(|_| Vec::new());
    for &def in CARDS.cards() {
        if let Some(color) = tap_and_sacrifice_land_color(def) {
            by_color[color.index()].push(def);
        }
    }

    let mut out = Vec::new();
    for color in COLORS {
        let lands = &by_color[color.index()];
        if lands.is_empty() {
            continue;
        }
        let Some(type_land) = type_granting_land(color) else {
            continue;
        };
        let Some(spell) = double_color_spell(color) else {
            continue;
        };
        let with_interaction = leak_slice(vec![type_land, spell]);
        let control_interaction = leak_slice(vec![spell]);
        let hand = leak_slice(vec![spell]);

        for &def in lands {
            out.push((
                def.name,
                Scenario::new(leak_str(format!(
                    "payment: {} beside tapped {type_land} pays for {spell}",
                    def.name
                )))
                .interaction(with_interaction)
                .permanents(
                    P0,
                    leak_slice(vec![
                        Permanent::new(def.name),
                        Permanent::new(type_land).tapped(),
                    ]),
                )
                .hand(P0, hand),
            ));
            out.push((
                def.name,
                Scenario::new(leak_str(format!(
                    "payment: {} alone pays for {spell}",
                    def.name
                )))
                .interaction(control_interaction)
                .permanents(P0, leak_slice(vec![Permanent::new(def.name)]))
                .hand(P0, hand),
            ));
        }
    }
    out
}

/// Whether `def` has a `WebSlinging` cost of one colored mana; returns that color.
fn web_slinging_color(def: &CardDef) -> Option<ManaColor> {
    def.front().casting.iter().find_map(|option| match *option {
        CastingOption::Keyed {
            keyword: CostKeyword::WebSlinging,
            cost,
        } => single_colored_mana(cost),
        _ => None,
    })
}

/// Finds a creature in `CARDS` with a `{2}, {Q}` mana ability that can produce `color`.
fn untap_mana_creature(color: ManaColor) -> Option<&'static str> {
    CARDS
        .cards()
        .iter()
        .find(|def| {
            let face = def.front();
            face.types.contains(Types::CREATURE)
                && face.abilities.iter().any(|a| {
                    a.kind() == AbilityKind::Mana
                        && a.condition().is_none()
                        && a.cost().mana == ManaCost::generic(2)
                        && a.cost().parts() == [CostPart::UNTAP]
                        && a.produces().includes(color)
                })
        })
        .map(|def| def.name)
}

/// Finds a creature in `CARDS` that borrows activated abilities from creature cards in graveyards.
fn graveyard_ability_borrower() -> Option<&'static str> {
    CARDS
        .cards()
        .iter()
        .find(|def| {
            let face = def.front();
            face.types.contains(Types::CREATURE)
                && face.abilities.iter().any(|a| {
                    a.layer().is_some_and(|layer| {
                        layer.condition.is_none()
                            && matches!(layer.affected, Objects::This)
                            && layer.modifications.iter().any(|m| {
                                matches!(
                                    m,
                                    Modification::Lend(lent)
                                        if lent.from == LentFrom::Graveyards(Filter::Types(Types::CREATURE))
                                            && lent.which == Lends::Activated
                                )
                            })
                    })
                })
        })
        .map(|def| def.name)
}

/// Finds a vanilla creature in `CARDS`, preferring Grizzly Bears.
fn vanilla_creature() -> Option<&'static str> {
    let matches = |def: &CardDef| {
        let face = def.front();
        def.faces.len() == 1
            && face.types == Types::CREATURE
            && face.abilities.is_empty()
            && face.casting.is_empty()
            && face.keywords.is_empty()
    };
    CARDS
        .get(names::GRIZZLY_BEARS)
        .filter(|&def| matches(def))
        .or_else(|| CARDS.from_store().iter().copied().find(|&def| matches(def)))
        .or_else(|| CARDS.cards().iter().copied().find(|&def| matches(def)))
        .map(|def| def.name)
}

/// Two basic lands that do not produce `color`.
fn off_color_basics(color: ManaColor) -> [&'static str; 2] {
    const BASICS: [(ManaColor, &str); 5] = [
        (ManaColor::Red, names::MOUNTAIN),
        (ManaColor::Black, names::SWAMP),
        (ManaColor::Blue, names::ISLAND),
        (ManaColor::Green, names::FOREST),
        (ManaColor::White, names::PLAINS),
    ];
    let mut picked = BASICS
        .into_iter()
        .filter(|&(c, _)| c != color)
        .map(|(_, name)| name);
    [picked.next().unwrap(), picked.next().unwrap()]
}

fn web_slinging_untap_scenarios() -> Vec<(&'static str, Scenario)> {
    let mut by_color: [Vec<&'static CardDef>; 5] = std::array::from_fn(|_| Vec::new());
    for &def in CARDS.cards() {
        if let Some(color) = web_slinging_color(def) {
            by_color[color.index()].push(def);
        }
    }

    let Some(borrower) = graveyard_ability_borrower() else {
        return Vec::new();
    };
    let Some(vanilla) = vanilla_creature() else {
        return Vec::new();
    };

    let mut out = Vec::new();
    for color in COLORS {
        let cards = &by_color[color.index()];
        if cards.is_empty() {
            continue;
        }
        let Some(untap_creature) = untap_mana_creature(color) else {
            continue;
        };
        let basics = leak_slice(off_color_basics(color).to_vec());
        let direct_neg_interaction = leak_slice(vec![untap_creature]);
        let direct_pos_interaction = leak_slice(vec![untap_creature, vanilla]);
        let borrowed_neg_interaction = leak_slice(vec![borrower, untap_creature]);
        let borrowed_pos_interaction = leak_slice(vec![borrower, untap_creature, vanilla]);
        let direct_neg_perms = leak_slice(vec![Permanent::new(untap_creature).tapped()]);
        let direct_pos_perms = leak_slice(vec![
            Permanent::new(untap_creature).tapped(),
            Permanent::new(vanilla).tapped(),
        ]);
        let borrowed_neg_perms = leak_slice(vec![Permanent::new(borrower).tapped()]);
        let borrowed_pos_perms = leak_slice(vec![
            Permanent::new(borrower).tapped(),
            Permanent::new(vanilla).tapped(),
        ]);
        let graveyard = leak_slice(vec![untap_creature]);

        for &def in cards {
            let hand = leak_slice(vec![def.name]);
            out.push((
                def.name,
                Scenario::new(leak_str(format!(
                    "payment: {} cannot web-sling by untapping the only tapped {untap_creature}",
                    def.name
                )))
                .interaction(direct_neg_interaction)
                .battlefield(P0, basics)
                .permanents(P0, direct_neg_perms)
                .hand(P0, hand),
            ));
            out.push((
                def.name,
                Scenario::new(leak_str(format!(
                    "payment: {} web-slings by untapping {untap_creature} and returning tapped {vanilla}",
                    def.name
                )))
                .interaction(direct_pos_interaction)
                .battlefield(P0, basics)
                .permanents(P0, direct_pos_perms)
                .hand(P0, hand),
            ));
            out.push((
                def.name,
                Scenario::new(leak_str(format!(
                    "payment: {} cannot web-sling by untapping the only tapped {borrower} borrowing {untap_creature}",
                    def.name
                )))
                .interaction(borrowed_neg_interaction)
                .battlefield(P0, basics)
                .permanents(P0, borrowed_neg_perms)
                .graveyard(P0, graveyard)
                .hand(P0, hand),
            ));
            out.push((
                def.name,
                Scenario::new(leak_str(format!(
                    "payment: {} web-slings by untapping {borrower} borrowing {untap_creature} and returning tapped {vanilla}",
                    def.name
                )))
                .interaction(borrowed_pos_interaction)
                .battlefield(P0, basics)
                .permanents(P0, borrowed_pos_perms)
                .graveyard(P0, graveyard)
                .hand(P0, hand),
            ));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use vellum_card::{Castings, FaceIx};
    use vellum_cards::{CARDS, names};
    use vellum_engine::table::Capability;
    use vellum_engine::{DecisionKind, Step, TurnStep, Zone};
    use vellum_exhaust::{exhaust, invariants};
    use vellum_scenario::{Action, Live, P0, Scenario};

    fn find_scenario<'a>(scenarios: &[(&'static str, &'a Scenario)], needle: &str) -> &'a Scenario {
        scenarios
            .iter()
            .find(|(_, s)| s.name.contains(needle))
            .unwrap_or_else(|| {
                let names: Vec<_> = scenarios.iter().map(|(_, s)| s.name).collect();
                panic!("expected scenario matching {needle:?}, have {names:?}")
            })
            .1
    }

    fn count_in_zone(live: &Live, zone: Zone, card: &str) -> usize {
        let s = live.state();
        match zone {
            Zone::Battlefield => s
                .battlefield()
                .iter()
                .filter(|&&slot| s.controller(slot) == P0 && live.name(slot) == card)
                .count(),
            Zone::Hand => s
                .hand_by_definition(P0)
                .iter()
                .filter(|&&slot| live.name(slot) == card)
                .count(),
            Zone::Graveyard => s
                .graveyard(P0)
                .iter()
                .filter(|&&slot| live.name(slot) == card)
                .count(),
            other => panic!("unexpected zone {other:?}"),
        }
    }

    fn assert_svyelunite_cast_and_references(scenario: &Scenario) {
        let searched = exhaust(
            &CARDS,
            scenario,
            super::super::BOUNDS,
            invariants,
            invariants,
        )
        .unwrap_or_else(|found| panic!("exhaust failed on {}:\n{found}", scenario.name));
        assert!(
            searched.nodes > 0,
            "{} must explore at least one decision, not auto-pass",
            scenario.name
        );

        let mut live = Live::new(&CARDS, scenario).expect("live setup");
        live.position(Action::pass(P0))
            .unwrap_or_else(|e| panic!("position failed on {}: {e}", scenario.name));
        assert!(
            live.table().can(Capability::SacrificeAlternative),
            "{} must enable reference_sequences via SacrificeAlternative",
            scenario.name
        );
        assert!(
            !live.state().is_derived_stale(),
            "root position must have fresh derived state in {}",
            scenario.name
        );
        vellum_engine::check_references(live.state(), live.table())
            .unwrap_or_else(|v| panic!("root check_references failed on {}: {v:?}", scenario.name));

        live.act(Action::cast(P0, names::LORD_OF_ATLANTIS))
            .unwrap_or_else(|e| {
                panic!("failed to cast Lord of Atlantis in {}: {e}", scenario.name)
            });
        live.act(Action::Resolve).unwrap_or_else(|e| {
            panic!(
                "failed to resolve Lord of Atlantis in {}: {e}",
                scenario.name
            )
        });
        assert_eq!(
            count_in_zone(&live, Zone::Battlefield, names::LORD_OF_ATLANTIS),
            1,
            "Lord of Atlantis must enter the battlefield in {}",
            scenario.name
        );
        assert_eq!(
            count_in_zone(&live, Zone::Graveyard, names::SVYELUNITE_TEMPLE),
            1,
            "Svyelunite Temple must be sacrificed in {}",
            scenario.name
        );
    }

    fn assert_web_slinging_denied(scenario: &Scenario) {
        exhaust(
            &CARDS,
            scenario,
            super::super::BOUNDS,
            invariants,
            invariants,
        )
        .unwrap_or_else(|found| panic!("exhaust failed on {}:\n{found}", scenario.name));

        let mut live = Live::new(&CARDS, scenario).expect("live setup");
        let step = live
            .position(Action::pass(P0))
            .unwrap_or_else(|e| panic!("position failed on {}: {e}", scenario.name));
        if let Step::Decide(d) = step {
            let at = live.state().turn();
            if d.kind == DecisionKind::Priority
                && d.player == P0
                && at.number() == 1
                && at.step() == TurnStep::PrecombatMain
            {
                let offered_cast = live.picks(&d).into_iter().any(|(_, action)| {
                    matches!(
                        action,
                        Action::Cast {
                            player: P0,
                            card,
                            ..
                        } if card == names::SPIDER_MAN_WEB_SLINGER
                    )
                });
                assert!(
                    !offered_cast,
                    "Spider-Man, Web-Slinger must not be castable in {}",
                    scenario.name
                );
            }
        }
    }

    fn assert_web_slinging_allowed(scenario: &Scenario, untap_source: &str) {
        let searched = exhaust(
            &CARDS,
            scenario,
            super::super::BOUNDS,
            invariants,
            invariants,
        )
        .unwrap_or_else(|found| panic!("exhaust failed on {}:\n{found}", scenario.name));
        assert!(
            searched.nodes > 0,
            "{} must explore the web-slinging cast",
            scenario.name
        );

        let mut live = Live::new(&CARDS, scenario).expect("live setup");
        live.act(Action::Cast {
            player: P0,
            card: names::SPIDER_MAN_WEB_SLINGER,
            face: FaceIx::FRONT,
            costs: Castings::only(0),
        })
        .unwrap_or_else(|e| panic!("failed to cast Spider-Man in {}: {e}", scenario.name));
        live.act(Action::Resolve)
            .unwrap_or_else(|e| panic!("failed to resolve Spider-Man in {}: {e}", scenario.name));

        assert_eq!(
            count_in_zone(&live, Zone::Battlefield, names::SPIDER_MAN_WEB_SLINGER),
            1,
            "Spider-Man, Web-Slinger must enter the battlefield in {}",
            scenario.name
        );
        assert_eq!(
            count_in_zone(&live, Zone::Battlefield, names::GRIZZLY_BEARS),
            0,
            "Grizzly Bears must leave the battlefield in {}",
            scenario.name
        );
        assert_eq!(
            count_in_zone(&live, Zone::Hand, names::GRIZZLY_BEARS),
            1,
            "Grizzly Bears must be returned to hand in {}",
            scenario.name
        );
        let s = live.state();
        let untapped_source = s.battlefield().iter().any(|&slot| {
            s.controller(slot) == P0
                && live.name(slot) == untap_source
                && !s.object(slot).is_tapped()
        });
        assert!(
            untapped_source,
            "{untap_source} must be untapped after paying web-slinging in {}",
            scenario.name
        );
    }

    #[test]
    fn competing_mana_uses_are_exercised() {
        let temple_scenarios = super::super::every_scenario::scenarios_of(names::SVYELUNITE_TEMPLE);
        let with_yavimaya = find_scenario(
            &temple_scenarios,
            "payment: Svyelunite Temple beside tapped Yavimaya, Cradle of Growth pays for Lord of Atlantis",
        );
        let without_yavimaya = find_scenario(
            &temple_scenarios,
            "payment: Svyelunite Temple alone pays for Lord of Atlantis",
        );
        assert_svyelunite_cast_and_references(with_yavimaya);
        assert_svyelunite_cast_and_references(without_yavimaya);

        let spider_scenarios =
            super::super::every_scenario::scenarios_of(names::SPIDER_MAN_WEB_SLINGER);
        let existing_direct = find_scenario(
            &spider_scenarios,
            "untapping the only tapped creature for {W} cannot pay web-slinging",
        );
        let direct_denied = find_scenario(
            &spider_scenarios,
            "payment: Spider-Man, Web-Slinger cannot web-sling by untapping the only tapped Pili-Pala",
        );
        let direct_allowed = find_scenario(
            &spider_scenarios,
            "payment: Spider-Man, Web-Slinger web-slings by untapping Pili-Pala and returning tapped Grizzly Bears",
        );
        let borrowed_denied = find_scenario(
            &spider_scenarios,
            "payment: Spider-Man, Web-Slinger cannot web-sling by untapping the only tapped Necrotic Ooze borrowing Pili-Pala",
        );
        let borrowed_allowed = find_scenario(
            &spider_scenarios,
            "payment: Spider-Man, Web-Slinger web-slings by untapping Necrotic Ooze borrowing Pili-Pala and returning tapped Grizzly Bears",
        );

        assert_web_slinging_denied(existing_direct);
        assert_web_slinging_denied(direct_denied);
        assert_web_slinging_allowed(direct_allowed, names::PILI_PALA);
        assert_web_slinging_denied(borrowed_denied);
        assert_web_slinging_allowed(borrowed_allowed, names::NECROTIC_OOZE);
    }
}
