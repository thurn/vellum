//! Witnesses for creatures meeting each other: the creatures a fight takes, the blockers that
//! flanking, the evasion keywords, and infect and wither tell apart, and the other attackers
//! that "attacks alone" and "at least two other creatures attack" need.

use vellum_card::{DealtTo, Declared, Face, Governed, Keywords, Modification, TurnStep, Types};
use vellum_engine::card::{Ability, CardDef, TriggerEvent};
use vellum_scenario::{P0, P1, Permanent};
use vellum_scenario_types::ME;

use super::Witness;
use crate::derive::play::Stimulus;
use crate::derive::position::{Place, TURN};
use crate::derive::recipe::{Opening, source_name};
use crate::{names, props};

/// `Effect::Fight`: player 0 gets Balduvian Bears and player 1 Wind Drake, a 2/2 flier (so a
/// filter of fliers has a target), and Craw Wurm, a 6/4, so that which creature fights which
/// changes who dies.
pub(super) const FIGHT_PAIR: Witness = Witness {
    words: "with creatures to fight",
    mine: &[Permanent::new(names::BALDUVIAN_BEARS)],
    theirs: &[
        Permanent::new(names::WIND_DRAKE),
        Permanent::new(names::CRAW_WURM),
    ],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// Flanking's "a creature without flanking" (CR 702.25a): player 1 gets an untapped Benalish
/// Cavalry, which has flanking, beside Balduvian Bears, which has none, so that a flanking
/// attacker meets a blocker its trigger ignores as well as one it shrinks. A mutant that drops
/// the filter shrinks the Cavalry too.
const FLANKING_BLOCKER: Witness = Witness {
    words: "with a blocker with flanking",
    mine: &[],
    theirs: &[
        Permanent::new(names::BENALISH_CAVALRY),
        Permanent::new(names::BALDUVIAN_BEARS),
    ],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// "Attacks alone" (CR 506.5), exalted's trigger: player 0 gets Balduvian Bears, under its
/// control since the turn began, so the openings attack with one creature, which attacks
/// alone, and with two, which triggers nothing. A mutant that triggers on any attack differs
/// on the second.
const SECOND_ATTACKER: Witness = Witness {
    words: "with a second attacker",
    mine: &[Permanent::new(names::BALDUVIAN_BEARS)],
    theirs: &[],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// Training ("attacks with another creature with greater power"): player 0 gets Balduvian Bears
/// (2/2) and Craw Wurm (6/4), so the openings exercise attacking with equal/smaller and with
/// greater power.
const TRAINING_PARTNERS: Witness = Witness {
    words: "with a greater-power attacker",
    mine: &[
        Permanent::new(names::BALDUVIAN_BEARS),
        Permanent::new(names::CRAW_WURM),
    ],
    theirs: &[],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// Enlist (CR 702.154a): player 0 gets an eligible 3-power Hill Giant and a summoning-sick
/// Balduvian Bears, so the openings exercise enlisting a creature and excluding a
/// summoning-sick one.
const ENLIST_PARTNERS: Witness = Witness {
    words: "with a creature to enlist",
    mine: &[
        Permanent::new(names::HILL_GIANT),
        Permanent::new(names::BALDUVIAN_BEARS).sick(),
    ],
    theirs: &[],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// A count of attackers above one (battalion's "this creature and at least two other creatures
/// attack", "whenever you attack with three or more creatures"): player 0 gets two Balduvian
/// Bears, under its control since the turn began, so the openings attack with one, two and
/// three creatures. A mutant whose count is one more or one fewer differs on one of them.
const TWO_MORE_ATTACKERS: Witness = Witness {
    words: "with two more attackers",
    mine: &[
        Permanent::new(names::BALDUVIAN_BEARS),
        Permanent::new(names::BALDUVIAN_BEARS),
    ],
    theirs: &[],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// Fear, intimidate, skulk and horsemanship (CR 702.36b, CR 702.13b, CR 702.118b,
/// CR 702.31b): player 1 gets untapped blockers of each kind, Balduvian Bears (a green 2/2),
/// Ornithopter (an artifact creature), Dross Prowler (a black 2/1), Shu Cavalry (with
/// horsemanship) and Craw Wurm (a 6/4). Each is a legal blocker under some of the keywords
/// and not under others, so a mutant that swaps one keyword for another changes which blocks
/// are offered.
const EVASION_BLOCKERS: Witness = Witness {
    words: "with blockers of each kind",
    mine: &[],
    theirs: &[
        Permanent::new(names::BALDUVIAN_BEARS),
        Permanent::new(names::ORNITHOPTER),
        Permanent::new(names::DROSS_PROWLER),
        Permanent::new(names::SHU_CAVALRY),
        Permanent::new(names::CRAW_WURM),
    ],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// Infect and wither (CR 702.90c, CR 702.80a): player 1 gets untapped blockers, Balduvian
/// Bears with a +1/+1 counter, which a -1/-1 counter cancels (CR 704.5q), and Craw Wurm (a
/// 6/4), which survives the counters of a small attacker and shows how many it got. A mutant
/// that marks damage instead leaves no counters, and one that forgets the pairs leaves both
/// kinds on the Bears.
const DAMAGE_COUNTER_BLOCKERS: Witness = Witness {
    words: "with blockers for -1/-1 counters",
    mine: &[],
    theirs: &[
        Permanent::new(names::BALDUVIAN_BEARS).counters(vellum_card::CounterKind::PlusOne, 1),
        Permanent::new(names::CRAW_WURM),
    ],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// "Can't be blocked by [filter]", "except by [filter]", "except by N or more" and "by more
/// than N creatures" (`Governed::BlockedBy`, CR 509.1b): player 1 gets four untapped
/// blockers, Wall of Stone (a Wall), Wind Drake (a 2/2 flier), Balduvian Bears (a 2/2) and
/// Craw Wurm (a 6/4). Each filter of the forms accepts one of them and refuses another, and
/// four creatures are one more than any count up to three needs, so a mutant that changes the
/// filter, the form or the number changes which blocks are offered.
const BLOCKED_BY_BLOCKERS: Witness = Witness {
    words: "with blockers for a blocking restriction",
    mine: &[],
    theirs: &[
        Permanent::new(names::WALL_OF_STONE),
        Permanent::new(names::WIND_DRAKE),
        Permanent::new(names::BALDUVIAN_BEARS),
        Permanent::new(names::CRAW_WURM),
    ],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// "Deals combat damage to a creature" (see CR 603.2c): player 1 gets two untapped
/// creatures, Balduvian Bears and Ornithopter, which the listener attacks into or blocks, so
/// that it deals combat damage to one or two creatures and triggers once for each. A mutant
/// that triggers on damage to a player instead triggers on none of them.
const CREATURES_TO_DAMAGE: Witness = Witness {
    words: "with creatures to block and be blocked by",
    mine: &[],
    theirs: &[
        Permanent::new(names::BALDUVIAN_BEARS),
        Permanent::new(names::ORNITHOPTER),
    ],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// Whether a static ability of `def` restricts which creatures may block, or how many.
fn restricts_blockers(def: &CardDef) -> bool {
    (def.faces
        .iter()
        .flat_map(|face| face.abilities.iter().chain(face.grants)))
    .filter_map(Ability::rule)
    .any(|rule| {
        matches!(
            rule.what,
            Governed::BlockedBy { .. } | Governed::BeBlocked(_)
        )
    })
}

/// A rule of how creatures assign combat damage (`Governed::AssignsCombatDamage`, CR 510.1a):
/// player 0 gets Craw Wurm (a 6/4) to attack with, and player 1 Balduvian Bears (a 2/2) to
/// block. The Wurm's power and toughness differ, so assigning by toughness or not at all
/// changes the damage it deals, and a blocked creature that may assign its damage as though
/// it weren't blocked asks.
const DAMAGE_ASSIGNMENT: Witness = Witness {
    words: "with creatures whose damage assignment differs",
    mine: &[Permanent::new(names::CRAW_WURM)],
    theirs: &[Permanent::new(names::BALDUVIAN_BEARS)],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// Whether a static ability of `def` changes how creatures assign combat damage.
fn assigns_damage(def: &CardDef) -> bool {
    (def.faces
        .iter()
        .flat_map(|face| face.abilities.iter().chain(face.grants)))
    .filter_map(Ability::rule)
    .any(|rule| matches!(rule.what, Governed::AssignsCombatDamage { .. }))
}

/// The keywords [`EVASION_BLOCKERS`] tells apart.
const BLOCKING_RESTRICTIONS: Keywords = Keywords::FEAR
    .union(Keywords::INTIMIDATE)
    .union(Keywords::SKULK)
    .union(Keywords::HORSEMANSHIP);

/// Whether a face of `def` has, or a static ability of it grants, one of `keywords`.
fn has_any(def: &CardDef, keywords: Keywords) -> bool {
    def.faces.iter().any(|face| {
        face.keywords.intersects(keywords)
            || (face.abilities.iter().chain(face.grants))
                .filter_map(Ability::layer)
                .flat_map(|layer| layer.modifications)
                .any(|m| matches!(m, Modification::AddKeywords(k) if k.intersects(keywords)))
    })
}

/// The combat witnesses `def` needs, each once.
pub(super) fn combat_witnesses(def: &CardDef) -> Vec<&'static Witness> {
    let abilities = def
        .faces
        .iter()
        .flat_map(|face| face.abilities.iter().chain(face.grants));
    let mut found = Vec::new();
    if abilities.clone().any(Ability::is_flanking) {
        found.push(&FLANKING_BLOCKER);
    }
    if abilities.clone().any(Ability::is_enlist) {
        found.push(&ENLIST_PARTNERS);
    }
    let counts = abilities
        .filter_map(Ability::trigger)
        .filter_map(|trigger| match trigger.event {
            TriggerEvent::AttacksWith(declared) => Some(declared),
            TriggerEvent::PlayerAttacks(declared) if declared != Declared::ANY => Some(declared),
            _ => None,
        });
    let most = counts.map(Declared::number).max();
    if most.is_some() {
        found.push(&SECOND_ATTACKER);
    }
    if most.is_some_and(|n| n > 1) {
        found.push(&TWO_MORE_ATTACKERS);
    }
    if (def.faces.iter())
        .flat_map(|face| face.abilities.iter().chain(face.grants))
        .filter_map(Ability::trigger)
        .any(|trigger| matches!(trigger.event, TriggerEvent::AttacksWithOther(_)))
    {
        found.push(&TRAINING_PARTNERS);
    }
    if (def.faces.iter())
        .flat_map(|face| face.abilities.iter().chain(face.grants))
        .filter_map(Ability::trigger)
        .any(|trigger| {
            matches!(
                trigger.event,
                TriggerEvent::DealsDamage {
                    to: DealtTo::Permanent(_),
                    ..
                }
            )
        })
    {
        found.push(&CREATURES_TO_DAMAGE);
    }
    if has_any(def, BLOCKING_RESTRICTIONS) {
        found.push(&EVASION_BLOCKERS);
    }
    if restricts_blockers(def) {
        found.push(&BLOCKED_BY_BLOCKERS);
    }
    if assigns_damage(def) {
        found.push(&DAMAGE_ASSIGNMENT);
    }
    if has_any(def, Keywords::DAMAGE_AS_COUNTERS) {
        found.push(&DAMAGE_COUNTER_BLOCKERS);
    }
    if changes_matched_damage(def) {
        found.push(&DAMAGE_SOURCES);
    }
    if chooses_graveyard_planeswalker(def) {
        found.push(&GRAVEYARD_PLANESWALKER);
    }
    found
}

/// A graveyard filter with a planeswalker branch (`AnyOf` containing `Types::PLANESWALKER`):
/// player 0's graveyard holds a planeswalker so dropping or replacing that branch changes
/// what can be returned.
const GRAVEYARD_PLANESWALKER: Witness = Witness {
    words: "with a planeswalker in graveyard",
    mine: &[],
    theirs: &[],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[names::JACE_WIELDER_OF_MYSTERIES],
    mine_library: &[],
    prelude: &[],
};

pub(in crate::derive) fn blocks_only_flying(def: &CardDef) -> bool {
    def.faces
        .iter()
        .flat_map(|face| face.abilities.iter().chain(face.grants))
        .filter_map(Ability::rule)
        .any(|rule| {
            matches!(
                rule.what,
                Governed::BlocksOnly {
                    attackers: vellum_card::Filter::Keywords(Keywords::FLYING),
                    ..
                }
            )
        })
}

fn chooses_graveyard_planeswalker(def: &CardDef) -> bool {
    let mut found = false;
    def.walk(&mut |node| {
        if let vellum_card::Node::Filter(vellum_card::Filter::AnyOf(parts)) = node
            && parts.contains(&vellum_card::Filter::Types(
                vellum_card::Types::PLANESWALKER,
            ))
        {
            found = true;
        }
    });
    found
}

/// A damage replacement's `DamageMatch` (Torbran, Thane of Red Fell's "a red source you
/// control would deal damage to an opponent or a permanent an opponent controls"): player 0
/// gets a red Hill Giant and a blue Wetland Sambar, which attack together, and player 1 gets a
/// creature of their own that blocks one of them. Whether the source is red, whose it is and
/// who is dealt the damage then each change how much is dealt.
const DAMAGE_SOURCES: Witness = Witness {
    words: "with a red and a nonred attacker",
    mine: &[
        Permanent::new(names::HILL_GIANT),
        Permanent::new(crate::props::VANILLA.card),
    ],
    theirs: &[Permanent::new(names::BALDUVIAN_BEARS)],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// Whether `def` has a damage replacement that applies only to some sources, recipients or
/// kinds of damage ([`DAMAGE_SOURCES`]).
fn changes_matched_damage(def: &CardDef) -> bool {
    (def.faces.iter())
        .flat_map(|face| face.abilities)
        .filter_map(Ability::replacement)
        .any(|r| {
            matches!(r.replaces, vellum_card::Replaced::Damage(matching)
                if *matching != vellum_card::DamageMatch::ANY)
        })
}

const EXTRA_ATTACKERS: &[&str] = &[
    props::VANILLA.card,
    props::GREEN_CREATURE.card,
    props::GREEN_WHITE_CREATURE.card,
    props::FLIER.card,
];

/// Provide `n + 1` attackers for `AttacksWith(n)` / `PlayerAttacks(n)` so branches attack with
/// both `n` and `n + 1` creatures (e.g. "attacks alone" vs "one or more").
pub(super) fn attacker_counts(
    def: &'static CardDef,
    place: Place,
    face: &Face,
    out: &mut Vec<Opening>,
) {
    let needed = face
        .abilities
        .iter()
        .filter_map(Ability::trigger)
        .filter(|t| !t.delayed)
        .filter_map(|t| match t.event {
            TriggerEvent::AttacksWith(d) | TriggerEvent::PlayerAttacks(d) if d.number() >= 1 => {
                Some(d.number())
            }
            _ => None,
        })
        .max();
    let Some(n) = needed else {
        return;
    };
    let want = usize::from(n) + 1;
    let mut opening = Opening::new(def, place, "attack with multiple creatures");
    let already = usize::from(face.types.contains(Types::CREATURE));
    for &card in EXTRA_ATTACKERS.iter().take(want.saturating_sub(already)) {
        opening.permanent(P0, card);
    }
    opening.stimuli.extend([
        Stimulus::PassUntil(TURN, TurnStep::EndOfCombat),
        Stimulus::Keep,
    ]);
    out.push(opening);
}

/// Declare one more attacker than the printed count. Exploring choices of
/// attackers can stop before the last creature joins the attack. Only a
/// trigger on the source attacking requires it to join the group. A player
/// can attack even when the source has defender.
pub(super) fn above_count(
    def: &'static CardDef,
    place: Place,
    declared: Declared,
    source_attacks: bool,
) -> Option<Opening> {
    let mut opening = Opening::new(def, place, "attack above the printed count");
    opening.start = opening.start.at(TURN, P0, TurnStep::BeginningOfCombat);
    opening.start.setup.players[P1.index()].permanents = &[];
    for player in &mut opening.start.setup.players {
        player.hand = &[];
    }
    opening.stimuli.clear();
    let mut count = usize::from(declared.number()) + 1;
    if source_attacks {
        opening
            .stimuli
            .push(Stimulus::Act(ME.attacks_with(source_name(def, place))));
        count -= 1;
    }
    for &card in EXTRA_ATTACKERS.get(..count)? {
        opening.permanent(P0, card);
        opening.stimuli.push(Stimulus::Act(ME.attacks_with(card)));
    }
    opening.stimuli.extend([
        Stimulus::PassUntil(TURN, TurnStep::DeclareAttackers),
        Stimulus::Keep,
    ]);
    Some(opening)
}
