//! Payments whose parts all take cards of one graveyard, one of them collecting evidence: a mana
//! ability that does ("{T}, Collect evidence 3: Add one mana of any color."), a spell cast by
//! collecting evidence rather than for its mana cost, one with evidence or an exile of cards as an
//! additional cost, one that takes evidence of what it targets, and an ability whose cost collects
//! evidence. Each card pays for one of them, so each cast is offered exactly when the cards can be
//! shared out, and every sequence of the answers it offers ends with it paid for.

use super::foragers::every_sequence_ends;
use super::*;
use crate::facade::card::{CastingOption, Castings, Keywords};
use crate::facade::ids::Slot;
use vellum_card::ManaCost as Price;
use vellum_card::prelude::{destroy, gain_life, target, you};
use vellum_card::{Players, RuleChange, TargetKind, TargetSpec};

const NEEDED: u8 = 4;
const VAULT_NEEDS: u8 = 3;

/// "You may collect evidence 4 rather than pay the mana cost for spells you cast."
static UNRAVELER: CardDef = vellum_card::card(
    "Evidence Unraveler",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::rule_change(&INSTEAD)],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
static INSTEAD: RuleChange = RuleChange::cast_for_evidence(Players::You, Filter::Any, NEEDED);

/// "{T}, Collect evidence 3: Add one mana of any color."
static VAULT: CardDef = vellum_card::card(
    "Evidence Vault",
    &[Face {
        types: Types::ARTIFACT,
        abilities: &[Ability::mana(
            Cost::of_parts(&[CostPart::TAP, CostPart::collect_evidence(VAULT_NEEDS)]),
            ManaSet::any_color(1),
        )],
        cost: vellum_card::mana("{2}"),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

/// "{2}, Collect evidence 2: You gain 1 life."
static ACTIVATOR: CardDef = vellum_card::card(
    "Evidence Activator",
    &[Face {
        types: Types::ENCHANTMENT,
        abilities: &[Ability::activated(Cost::of(
            vellum_card::mana("{2}"),
            &[CostPart::collect_evidence(2)],
        ))
        .effect(&gain_life(you(), 1))],
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);

const SORCERY: Face = Face {
    types: Types::SORCERY,
    cost: Price::generic(2),
    has_mana_cost: true,
    ..Face::EMPTY
};

static PLAIN: CardDef = vellum_card::card("Evidence Plain Spell", &[SORCERY]);
/// "As an additional cost to cast this spell, you may collect evidence 3."
static INQUIRY: CardDef = vellum_card::card(
    "Evidence Inquiry",
    &[Face {
        casting: &[CastingOption::Evidence(3)],
        ..SORCERY
    }],
);
/// "As an additional cost to cast this spell, exile two cards from your graveyard."
static EXHUMING: CardDef = vellum_card::card(
    "Evidence Exhuming Spell",
    &[Face {
        additional_cost: &[CostPart::exile(2, Zone::Graveyard, Filter::Any)],
        ..SORCERY
    }],
);
/// "As an additional cost to cast this spell, collect evidence 3 and exile two cards from your
/// graveyard." The evidence is chosen first, and leaves two cards.
static DOUBLE: CardDef = vellum_card::card(
    "Evidence Double Spell",
    &[Face {
        additional_cost: &[
            CostPart::collect_evidence(3),
            CostPart::exile(2, Zone::Graveyard, Filter::Any),
        ],
        ..SORCERY
    }],
);
static DELVING: CardDef = vellum_card::card(
    "Evidence Delving Spell",
    &[Face {
        cost: Price::generic(4),
        keywords: Keywords::DELVE,
        casting: &[CastingOption::Evidence(3)],
        ..SORCERY
    }],
);
/// "As an additional cost to cast this spell, sacrifice a creature."
static BLOODY: CardDef = vellum_card::card(
    "Evidence Bloody Spell",
    &[Face {
        additional_cost: &[CostPart::sacrifice(Filter::Types(Types::CREATURE))],
        ..SORCERY
    }],
);
static CREATURE: CardDef = vellum_card::card(
    "Evidence Creature",
    &[Face {
        types: Types::CREATURE,
        cost: Price::generic(2),
        power: Some(2),
        toughness: Some(2),
        has_mana_cost: true,
        ..Face::EMPTY
    }],
);
/// "As an additional cost to cast this spell, collect evidence X, where X is the total mana value
/// of the permanents this spell targets. Destroy up to one target artifact and up to one target
/// creature."
static NECROPSY: CardDef = vellum_card::card(
    "Evidence Necropsy",
    &[Face {
        additional_cost: &[CostPart::collect_evidence_of_targets()],
        abilities: &[Ability::spell()
            .targeting(&[
                TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::ARTIFACT)),
                TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE)),
            ])
            .effect(&destroy(target()))],
        ..SORCERY
    }],
);

static ONE: CardDef = vellum_card::card(
    "Evidence One",
    &[Face {
        cost: Price::generic(1),
        ..SORCERY
    }],
);
static THREE: CardDef = vellum_card::card(
    "Evidence Three",
    &[Face {
        cost: Price::generic(3),
        ..SORCERY
    }],
);

static EVIDENCE_CARDS: CardTable = CardTable::new(&[
    &LAND, &UNRAVELER, &VAULT, &ACTIVATOR, &PLAIN, &INQUIRY, &EXHUMING, &DOUBLE, &DELVING, &BLOODY,
    &CREATURE, &NECROPSY, &ONE, &THREE,
]);

const DECK: &[(u8, &str)] = &[
    (14, "Test Land"),
    (2, "Evidence Unraveler"),
    (4, "Evidence Vault"),
    (2, "Evidence Activator"),
    (6, "Evidence Plain Spell"),
    (2, "Evidence Inquiry"),
    (2, "Evidence Exhuming Spell"),
    (2, "Evidence Double Spell"),
    (2, "Evidence Delving Spell"),
    (2, "Evidence Bloody Spell"),
    (4, "Evidence Creature"),
    (2, "Evidence Necropsy"),
    (6, "Evidence One"),
    (4, "Evidence Three"),
    (6, "Test Land"),
];

/// Whether each of `cards`, mana values, can go to one part or to none so that `exiled` of them
/// are exiled as such and each of `needs` reaches its number.
fn shared_out(cards: &[u8], exiled: u8, needs: &mut Vec<u8>) -> bool {
    let Some((&card, rest)) = cards.split_first() else {
        return exiled == 0 && needs.iter().all(|&need| need == 0);
    };
    if shared_out(rest, exiled, needs) || (exiled > 0 && shared_out(rest, exiled - 1, needs)) {
        return true;
    }
    for i in 0..needs.len() {
        let before = needs[i];
        needs[i] = before.saturating_sub(card);
        let found = before > 0 && shared_out(rest, exiled, needs);
        needs[i] = before;
        if found {
            return true;
        }
    }
    false
}

/// Whether `lands`, `vaults` and `cards` pay `mana`, `exiled` cards and evidence for `needs`.
fn can_pay(
    mana: usize,
    lands: usize,
    vaults: usize,
    exiled: u8,
    needs: &[u8],
    cards: &[u8],
) -> bool {
    let through = mana.saturating_sub(lands);
    let mut all = needs.to_vec();
    all.extend(std::iter::repeat_n(VAULT_NEEDS, through));
    through <= vaults && shared_out(cards, exiled, &mut all)
}

/// What a cast of `def` with `costs` asks beside its mana: the cards it exiles and its evidence.
/// `None` for one whose exact answer the brute force leaves to the payment itself.
fn asks(def: &CardDef, costs: Castings) -> Option<(usize, u8, Vec<u8>)> {
    let mut needs = Vec::new();
    if costs.collects_evidence_instead() {
        needs.push(NEEDED);
    }
    if costs.contains(vellum_card::CastingIx::new(0)) {
        needs.push(3);
    }
    let mana = if costs.collects_evidence_instead() {
        0
    } else {
        2
    };
    if def.name == PLAIN.name || def.name == INQUIRY.name || def.name == NECROPSY.name {
        Some((mana, 0, needs))
    } else if def.name == EXHUMING.name {
        Some((mana, 2, needs))
    } else if def.name == DOUBLE.name {
        needs.push(3);
        Some((mana, 2, needs))
    } else {
        None
    }
}

/// A board of `seed`: the first player's main phase, with `subject` where it is cast or activated.
struct Dealt {
    s: State,
    slot: Slot,
    lands: usize,
    vaults: usize,
    /// The mana values of the cards in the graveyard.
    values: Vec<u8>,
}

fn dealt(t: &GameTable, rng: &mut SplitMix64, subject: &CardDef, seed: u64) -> Dealt {
    let mut s = State::new(t, seed, Profile::EXACT).unwrap();
    super::super::begin(t, &mut s);
    let p = s.turn().starting_player();
    // The opening hand goes back, so that the library has every card a board may take.
    for slot in crate::fixture_slots(s.zone(crate::facade::state::ZoneKey::Of(p, Zone::Hand))) {
        s.board().place(slot, Zone::Library).unwrap();
    }
    // With nothing to cast from its opening hand, the player's first turn may have gone by.
    s.settle_question();
    let mut turn = s.board();
    turn.set_active(p);
    turn.set_step(crate::facade::state::TurnStep::PrecombatMain);
    turn.set_priority(p);
    let (lands, vaults) = (rng.below(3) as usize, rng.below(3) as usize);
    let values: Vec<u8> = (0..rng.below(6))
        .map(|_| [0, 1, 1, 3][rng.below(4) as usize])
        .collect();
    for _ in 0..lands {
        place(t, &mut s, p, LAND.name, Zone::Battlefield).unwrap();
    }
    for _ in 0..vaults {
        place(t, &mut s, p, VAULT.name, Zone::Battlefield).unwrap();
    }
    place(t, &mut s, p, UNRAVELER.name, Zone::Battlefield).unwrap();
    place(t, &mut s, p, CREATURE.name, Zone::Battlefield).unwrap();
    for &value in &values {
        let name = match value {
            0 => LAND.name,
            1 => ONE.name,
            _ => THREE.name,
        };
        place(t, &mut s, p, name, Zone::Graveyard).unwrap();
    }
    let zone = if subject.name == ACTIVATOR.name {
        Zone::Battlefield
    } else {
        Zone::Hand
    };
    let slot = place(t, &mut s, p, subject.name, zone).unwrap();
    crate::facade::continuous::layers::refresh(&mut s, t, &mut Sink::off()).unwrap();
    Dealt {
        s,
        slot,
        lands,
        vaults,
        values,
    }
}

#[test]
fn each_card_of_a_graveyard_pays_for_one_part_on_seeded_boards() {
    let t = GameTable::new(
        vellum_kernel::format::Format::CONSTRUCTED,
        &EVIDENCE_CARDS,
        [DECK, DECK],
    )
    .unwrap();
    let subjects: [&CardDef; 8] = [
        &PLAIN, &INQUIRY, &EXHUMING, &DOUBLE, &DELVING, &BLOODY, &NECROPSY, &ACTIVATOR,
    ];
    let mut rng = SplitMix64::new(0xE71D);
    let (mut paid, mut instead, mut both) = (0, 0, 0);
    for board in 0..160u64 {
        let subject = subjects[(board % 8) as usize];
        let Dealt {
            s: before,
            slot,
            lands,
            vaults,
            values,
        } = dealt(&t, &mut rng, subject, board + 1);
        let activates = subject.name == ACTIVATOR.name;
        for payment in [Payment::KeepMostPayable, Payment::Greedy, Payment::Manual] {
            let ctx = format!(
                "{payment:?}, board {board}: {} with {lands} lands, {vaults} vaults, {values:?}",
                subject.name
            );
            let mut s = before;
            s.set_profile(Profile {
                payment,
                ..Profile::EXACT
            });
            let d = super::super::decide(&t, &mut s);
            let offers: Vec<(usize, Opt)> = (0..d.len())
                .filter_map(|i| Some((i, d.candidates.option(Choice(i as u16))?)))
                .filter(|(_, option)| {
                    matches!(option, Opt::Cast { slot: s, .. } | Opt::Activate { slot: s, .. }
                        if *s == slot)
                })
                .collect();
            if activates {
                let expected = can_pay(2, lands, vaults, 0, &[2], &values);
                assert_eq!(!offers.is_empty(), expected, "{ctx}");
            }
            let options = if subject.name == INQUIRY.name { 2 } else { 1 };
            let mut every = Vec::new();
            for option in 0..options {
                let costs = if option == 0 {
                    Castings::NONE
                } else {
                    Castings::only(0)
                };
                every.extend([costs, costs.with_evidence_instead()]);
            }
            for costs in every.into_iter().filter(|_| !activates) {
                let Some((mana, exiled, needs)) = asks(subject, costs) else {
                    continue;
                };
                let offered = (offers.iter())
                    .any(|(_, o)| matches!(o, Opt::Cast { costs: c, .. } if *c == costs));
                let expected = can_pay(mana, lands, vaults, exiled, &needs, &values);
                assert_eq!(offered, expected, "{costs:?} {ctx}");
                instead += usize::from(offered && costs.collects_evidence_instead());
                both += usize::from(offered && needs.len() == 2);
            }
            for (i, _) in offers {
                let mut next = s;
                let mut x = Scratch::new();
                crate::facade::apply(&mut next, &t, &mut x, &mut Replay, Choice(i as u16));
                assert_eq!(x.capacity_stall(), None, "{ctx}");
                let mut leaves = 60;
                every_sequence_ends(&t, &next, &ctx, &mut leaves, 0);
                paid += 1;
            }
        }
    }
    assert!(
        paid > 200 && instead > 30 && both > 0,
        "{paid} {instead} {both}"
    );
}
