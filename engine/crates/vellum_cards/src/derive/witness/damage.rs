//! Witnesses for instructions that deal or prevent damage.

use vellum_card::{
    AbilityKind, Amount, CardDef, CounterKind, Effect, Filter, Keywords, Node, PreventSide,
    Prevention, Recipients, Subject, TriggerEvent, Types,
};
use vellum_scenario::{Action, P0, P1, Permanent};
use vellum_scenario_types::ME;

use super::Witness;
use super::followed::{Followed, openings_with};
use crate::derive::play::Stimulus;
use crate::derive::position::Place;
use crate::derive::recipe::{Opening, source_name};
use crate::names;

/// `Effect::DealDamage` to a creature: player 1's 2/10 with no abilities, which survives up to
/// nine damage, so the damage marked on it, which the snapshot shows, is the amount dealt.
/// Every creature in the opening positions dies to two or three damage, and then a neighbour
/// that deals one more or one less ends the same.
pub(super) const LARGE_CREATURE: Witness = Witness {
    words: "with a creature of toughness 10",
    mine: &[],
    theirs: &[Permanent::new(names::INDOMITABLE_ANCIENTS)],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// A 10/10 flying creature of player 1's (Wind Drake with eight +1/+1 counters) for damage
/// spells and abilities that target only creatures with flying: `INDOMITABLE_ANCIENTS` has no
/// flying, and the default flier dies to both `n` and `n - 1` damage.
const LARGE_FLIER: Witness = Witness {
    words: "with a flying creature of toughness 10",
    mine: &[],
    theirs: &[Permanent::new(names::WIND_DRAKE).counters(CounterKind::PlusOne, 8)],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// Late damage witnesses appended in `followed` so earlier scenario numbers stay unchanged.
pub(super) fn late_damage_witnesses(def: &CardDef) -> Vec<&'static Witness> {
    let mut needs_flier = false;
    for ability in def
        .faces
        .iter()
        .flat_map(|face| face.abilities.iter().chain(face.grants))
    {
        let deals_damage = ability
            .data_effects()
            .any(|e| e.any(&|i| matches!(i, Effect::DealDamage { .. })));
        if !deals_damage {
            continue;
        }
        for target in ability.targets() {
            target.filter.walk(&mut |node| {
                if let Node::Filter(Filter::Keywords(k)) = node
                    && k.contains(Keywords::FLYING)
                {
                    needs_flier = true;
                }
            });
        }
    }
    if needs_flier {
        vec![&LARGE_FLIER]
    } else {
        Vec::new()
    }
}

/// Gated damage openings appended in `effect_openings`:
/// 1) Cast an `Amount::X` damage spell with `X = 1` targeting a large creature so `only players`
///    and `Objects::This` recipients cannot hide behind `X = 0` or player-only branches.
/// 2) Deal 1 nonlethal damage with Cunning Sparkmage to a creature that triggers on being dealt
///    damage (`TriggerEvent::IsDealtDamage`).
pub(super) fn damage_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    if def.name != names::INDOMITABLE_ANCIENTS
        && def.front().abilities.iter().any(|a| {
            a.kind() == AbilityKind::Spell
                && !a.targets().is_empty()
                && a.data_effects().any(|e| {
                    e.any(&|i| {
                        matches!(
                            i,
                            Effect::DealDamage {
                                to: Recipients::Both(..) | Recipients::Permanents(_),
                                amount: Amount::X,
                            }
                        )
                    })
                })
        })
    {
        let mut opening = Opening::new(def, Place::Hand, "cast with X = 1 at a creature");
        opening.permanent(P1, names::INDOMITABLE_ANCIENTS);
        opening.admit(def, names::INDOMITABLE_ANCIENTS);
        opening
            .stimuli
            .push(Stimulus::Try(Action::cast(P0, def.name)));
        opening.stimuli.push(Stimulus::Aim(ME.x(1)));
        opening.aim(P0, names::INDOMITABLE_ANCIENTS);
        opening.stimuli.push(Stimulus::Keep);
        out.push(opening);
    }
    if def.name != names::CUNNING_SPARKMAGE {
        for place in Place::of(def) {
            let Place::Battlefield(ix) = place else {
                continue;
            };
            let face = def.face(ix);
            if !face.types.contains(Types::CREATURE) {
                continue;
            }
            let wants_damage = face.abilities.iter().any(|a| {
                a.trigger().is_some_and(|t| {
                    !t.delayed
                        && matches!(t.subject, Subject::This)
                        && matches!(t.event, TriggerEvent::IsDealtDamage { .. })
                })
            });
            if !wants_damage {
                continue;
            }
            let source = source_name(def, place);
            let mut opening = Opening::new(def, place, "deal 1 nonlethal damage to this creature");
            opening.permanent(P0, names::CUNNING_SPARKMAGE);
            opening.admit(def, names::CUNNING_SPARKMAGE);
            opening.stimuli.push(Stimulus::Try(Action::activate(
                P0,
                names::CUNNING_SPARKMAGE,
                0,
            )));
            opening.aim(P0, source);
            opening.stimuli.push(Stimulus::Keep);
            out.push(opening);
        }
    }
    high_prevention_openings(def, out);
}

/// For spells or activated abilities that prevent `Next(n)` damage (`n >= 2`) to a creature
/// or any target (such as Kei Takahashi or Master Healer), cast Incinerating Blast (6 damage)
/// at Indomitable Ancients (2/10) after applying the shield so `Next(n)`, `Next(n + 1)` and
/// `NextTime` leave distinct marked damage.
fn high_prevention_openings(def: &'static CardDef, out: &mut Vec<Opening>) {
    if def.name == names::INCINERATING_BLAST || def.name == names::INDOMITABLE_ANCIENTS {
        return;
    }
    let prevents_high_permanent = |ability: &vellum_card::Ability| {
        ability.data_effects().any(|e| {
            e.any(&|i| {
                matches!(
                    *i,
                    Effect::PreventDamage {
                        prevention: Prevention::Next(n),
                        to: Recipients::Permanents(_) | Recipients::Both(..),
                        side,
                        ..
                    } if n >= 2 && side != PreventSide::By
                )
            })
        })
    };
    let mut emit = |place: Place, label: String, action: Action, targeted: bool| {
        let mut opening = Opening::new(def, place, format!("{label} then deal 6 damage"));
        for _ in 0..5 {
            opening.permanent(P0, names::MOUNTAIN);
        }
        opening.permanent(P1, names::INDOMITABLE_ANCIENTS);
        opening.admit(def, names::INDOMITABLE_ANCIENTS);
        opening.stimuli.push(Stimulus::Try(action));
        if targeted {
            opening.aim(P0, names::INDOMITABLE_ANCIENTS);
        }
        opening.cast(def, P0, names::INCINERATING_BLAST);
        opening.aim(P0, names::INDOMITABLE_ANCIENTS);
        opening.stimuli.push(Stimulus::Keep);
        out.push(opening);
    };
    if let Some(spell) = def.front().spell_ability()
        && prevents_high_permanent(spell)
    {
        emit(
            Place::Hand,
            "cast".to_owned(),
            Action::cast(P0, def.name),
            !spell.targets().is_empty(),
        );
    }
    for place in Place::of(def) {
        let Place::Battlefield(ix) = place else {
            continue;
        };
        let source = source_name(def, place);
        for (i, ability) in def.face(ix).abilities.iter().enumerate() {
            if ability.kind() != AbilityKind::Activated || !prevents_high_permanent(ability) {
                continue;
            }
            let Ok(index) = u8::try_from(i) else {
                continue;
            };
            emit(
                place,
                format!("activate {index}"),
                Action::activate(P0, source, index),
                !ability.targets().is_empty(),
            );
        }
    }
}

/// A shield against damage to a player shows nothing until damage comes. Player 0 casts
/// Flame Rift ("deals 4 damage to each player") once the shield is up, so each life total
/// shows how much was prevented and for whom: a shield moved to the other player, one that
/// prevents all of the damage or one more or less of it, or one that no longer covers
/// players, each leaves different totals.
const DAMAGE_EACH_PLAYER: Witness = Witness {
    words: "then deal 4 damage to each player",
    mine: &[
        Permanent::new(names::MOUNTAIN),
        Permanent::new(names::MOUNTAIN),
    ],
    theirs: &[],
    hand: &[names::FLAME_RIFT],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// As [`DAMAGE_EACH_PLAYER`] for a shield on a permanent: player 0 casts Pyroclasm ("deals 2
/// damage to each creature"), and the damage marked on each creature that survives it, which
/// the snapshot shows, is what the shield let through. Player 1's 2/10 survives two damage,
/// so a shield on it that prevents one more or one less still shows.
const DAMAGE_EACH_CREATURE: Witness = Witness {
    words: "then deal 2 damage to each creature",
    mine: &[
        Permanent::new(names::MOUNTAIN),
        Permanent::new(names::MOUNTAIN),
    ],
    theirs: &[Permanent::new(names::INDOMITABLE_ANCIENTS)],
    hand: &[names::PYROCLASM],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// The positions from which each spell or activated ability of `def` that prevents damage to
/// a player or a permanent is played again and followed by damage to every recipient of that
/// class: [`DAMAGE_EACH_PLAYER`] when the shield may cover a player, [`DAMAGE_EACH_CREATURE`]
/// when it may cover a permanent. A shield only on what a permanent deals is left out, since
/// neither spell's damage comes from a permanent.
pub(super) fn prevention_followed(def: &CardDef) -> Vec<Followed> {
    let shields = |players: bool| {
        move |effect: &Effect| match *effect {
            Effect::PreventDamage { to, side, .. } if side != PreventSide::By => match to {
                Recipients::Players(_) => players,
                Recipients::Permanents(_) => !players,
                Recipients::Both(..) => true,
            },
            _ => false,
        }
    };
    let mut out = Vec::new();
    for (players, witness, spell) in [
        (true, &DAMAGE_EACH_PLAYER, names::FLAME_RIFT),
        (false, &DAMAGE_EACH_CREATURE, names::PYROCLASM),
    ] {
        let only = openings_with(def, &shields(players));
        if !only.is_empty() {
            out.push(Followed {
                witness,
                only: Some(only),
                then: Some(ME.casts(spell)),
            });
        }
    }
    out
}
