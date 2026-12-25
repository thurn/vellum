//! "Enchanted creature doesn't untap during its controller's untap step" with no condition, of
//! an Aura or an Equipment: the lock shows only when the controller of a tapped creature that
//! carries it reaches an untap step. `thresholds` opens the lock of a condition on a number.

use vellum_card::{CardDef, Governed, Objects, Subtype};
use vellum_engine::TurnStep;
use vellum_engine::card::FaceIx;
use vellum_scenario::{Action, P0, P1, Permanent};

use super::super::effects::equip_ability;
use super::board;
use crate::derive::play::Stimulus;
use crate::derive::position::{LAST_TURN, Place};
use crate::derive::recipe::{Opening, source_name};
use crate::props;

pub(super) fn openings(def: &'static CardDef, place: Place, out: &mut Vec<Opening>) {
    let front = def.face(FaceIx::FRONT);
    let locks = front.abilities.iter().any(|ability| {
        ability.condition().is_none()
            && ability.rule().is_some_and(|rule| {
                matches!(rule.what, Governed::UntapInUntapStep(Objects::AttachedTo))
            })
    });
    // An Aura that has the creature lose a counter to untap: one with a counter to lose, and one
    // with none, which stays tapped.
    let counter = (front.grants.iter()).find_map(vellum_card::Ability::removes_to_untap);
    if !locks && counter.is_none() {
        return;
    }
    let host = props::VANILLA.card;
    let next_untap = |opening: &mut Opening, turn| {
        opening
            .stimuli
            .extend([Stimulus::PassUntil(turn, TurnStep::Upkeep), Stimulus::Keep]);
    };
    let aura = board::has_subtype(front, Subtype::Aura);
    match place {
        // The opponent's creature starts tapped, and would untap as their turn begins.
        Place::Hand if aura => {
            let mut opening = Opening::new(def, place, "enchant a tapped creature");
            board::add(&mut opening, def, P1, Permanent::new(host).tapped());
            opening
                .stimuli
                .push(Stimulus::Try(Action::cast(P0, def.name)));
            opening.aim(P0, host);
            next_untap(&mut opening, LAST_TURN);
            out.push(opening);
            if let Some(kind) = counter {
                let mut opening =
                    Opening::new(def, place, "enchant a tapped creature with counters");
                let host = Permanent::new(host).tapped().counters(kind, 2);
                board::add(&mut opening, def, P1, host);
                opening
                    .stimuli
                    .push(Stimulus::Try(Action::cast(P0, def.name)));
                opening.aim(P0, props::VANILLA.card);
                next_untap(&mut opening, LAST_TURN);
                out.push(opening);
            }
        }
        // Only its controller's creature can be equipped, so their own next turn shows it.
        Place::Battlefield(FaceIx::FRONT) if !aura => {
            let Some(equip) = equip_ability(front) else {
                return;
            };
            let mut opening = Opening::new(def, place, "equip a tapped creature");
            board::add(&mut opening, def, P0, Permanent::new(host).tapped());
            let equip = Action::activate(P0, source_name(def, place), equip);
            opening.stimuli.push(Stimulus::Try(equip));
            opening.aim(P0, host);
            next_untap(&mut opening, LAST_TURN + 1);
            out.push(opening);
        }
        _ => {}
    }
}
