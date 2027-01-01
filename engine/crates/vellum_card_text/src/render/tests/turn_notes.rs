//! What a permanent or the declaration of attackers noted this turn, against Oracle text.

use crate::continuous::LayerSpec;
use crate::effect::build::{draw, if_then};
use crate::prelude::{Ability, Amount, Condition, Objects, Players, Subtype, Trigger, you};
use crate::render::render_ability;
use crate::{Effect, Filter};
use vellum_card::TurnEffect;

fn render(effect: &'static Effect) -> String {
    render_ability(&Ability::spell().effect(effect))
}

/// Bell Borca, Spectral Sergeant's note, a paragraph of its own.
#[test]
fn a_power_noted_this_turn_renders_with_what_notes_it() {
    static NOTED: LayerSpec = LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[crate::phrases::power_is(&Amount::GreatestExiledThisTurn(
            Objects::This,
        ))],
    };
    assert_eq!(
        render_ability(&Ability::static_ability(&NOTED)),
        "Note the mana value of each card as it's put into exile.\nThis permanent's power is \
         equal to the greatest number noted for it this turn."
    );
}

/// Ramses, Assassin Lord's trigger, and its condition negated and asked of other players.
#[test]
fn a_player_attacked_with_a_kind_of_creature_renders_as_an_oracle_clause() {
    const ASSASSIN: Filter = Filter::Subtype(Subtype::Assassin);
    const fn attacked(attacker: Players, defender: Players) -> Condition {
        Condition::AttackedPlayerThisTurnWith {
            attacker,
            filter: &ASSASSIN,
            defender,
        }
    }
    static BY_YOU: Condition = attacked(Players::You, Players::ThatPlayer);
    static WIN: Ability = Ability::triggered(&Trigger::player_loses(Players::EachPlayer))
        .only_if(&BY_YOU)
        .effect(&Effect::Turn(TurnEffect::WinGame(Players::You)));
    static NEVER: Effect = if_then(
        Condition::Not(&attacked(Players::EachOpponent, Players::You)),
        &draw(you(), 1),
    );
    assert_eq!(
        render_ability(&WIN),
        "Whenever a player loses the game, if they were attacked this turn by an Assassin you \
         controlled, you win the game."
    );
    assert_eq!(
        render(&NEVER),
        "If you weren't attacked this turn by an Assassin an opponent controlled, draw a card."
    );
}
