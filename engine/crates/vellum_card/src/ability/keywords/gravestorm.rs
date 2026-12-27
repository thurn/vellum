//! Gravestorm, which copies its spell for each permanent that died this turn.

use crate::ability::{Ability, Behavior};
use crate::effect::{Amount, Effect, Objects, Players, Span, Tally, ZoneMoves};
use crate::filter::Filter;
use crate::ids::Zone;
use crate::trigger::{Trigger, TriggerEvent};

impl Ability {
    /// Gravestorm ([CR 702.69a]): "Gravestorm is a triggered ability that functions on the stack.
    /// 'Gravestorm' means 'When you cast this spell, copy it for each permanent that was put into a
    /// graveyard from the battlefield this turn. If the spell has any targets, you may choose new
    /// targets for any of the copies.'" The permanents are every player's, tokens included, and
    /// they are counted as the ability resolves, so one that dies in response counts too
    /// ([CR 608.2i]): "Some effects look back in time and require information about previous game
    /// states and actions rather than considering the current game state."
    ///
    /// [CR 608.2i]: https://yawgatog.com/resources/magic-rules/#R6082i
    /// [CR 702.69a]: https://yawgatog.com/resources/magic-rules/#R70269a
    pub const fn gravestorm() -> Ability {
        const COPY: Effect = Effect::CopySpell {
            spells: Objects::This,
            count: Ability::GRAVESTORM_COUNT,
            except: None,
            new_targets: true,
            controller: Players::You,
        };
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .effect(&COPY)
    }

    /// How many times gravestorm copies its spell ([`Ability::gravestorm`]).
    const GRAVESTORM_COUNT: Amount = Amount::Tally(
        Players::EachPlayer,
        Tally::ZoneMoves(ZoneMoves::put_into_graveyard(
            &Filter::Any,
            Some(Zone::Battlefield),
        )),
        Span::ThisTurn,
    );

    /// Whether this ability is gravestorm ([`Ability::gravestorm`]).
    pub fn is_gravestorm(&self) -> bool {
        matches!(
            self.body(),
            Behavior::Data(Effect::CopySpell {
                spells: Objects::This,
                count,
                except: None,
                new_targets: true,
                controller: Players::You,
            }) if *count == Ability::GRAVESTORM_COUNT
        ) && self
            .trigger()
            .is_some_and(|trigger| trigger.is_this(TriggerEvent::Casts))
    }
}
