// Generated from the card store by `just card header`: notes go below the end marker.
//! Curse of the Restless Dead {2}{B}
//! Enchantment — Aura Curse
//!
//! Enchant player
//! Whenever a land enchanted player controls enters, you create a 2/2 black Zombie creature token
//! with decayed. (It can't block. When it attacks, sacrifice it at end of combat.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ZOMBIE_DECAYED;

static LAND_ENTERS: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::Types(Types::LAND)),
)
.whose(Players::Enchanted);

pub static CARD: CardDef = Printed::CurseOfTheRestlessDead
    .abilities(&[
        Ability::spell().target(&TargetSpec::player()),
        Ability::triggered(&LAND_ENTERS).effect(&create_tokens(you(), &ZOMBIE_DECAYED, 1)),
    ])
    .wordings(&[Wording::of(1).says_you()])
    .card()
    .creating(&[&ZOMBIE_DECAYED]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CURSE: &str = Card::CurseOfTheRestlessDead;
    const ZOMBIE: &str = "Zombie Token";

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("the enchanted player's lands give you a decayed Zombie and yours don't")
                .hand(P0, &[CURSE, Card::Swamp])
                .hand(P1, &[Card::Island])
                .battlefield(P0, &[Card::Swamp; 3])
                .library(P0, &[Card::Swamp; 2])
                .library(P1, &[Card::Swamp; 2])
                .actions(&[
                    ME.casts(CURSE),
                    ME.targets_player(THEM),
                    Resolve,
                    ME.plays(Card::Swamp),
                    stack(0),
                    ME.controls(ZOMBIE, 0),
                    advance_to(2, TurnStep::PrecombatMain),
                    THEM.plays(Card::Island),
                    Resolve,
                    ME.controls(ZOMBIE, 1),
                    THEM.controls(ZOMBIE, 0),
                ]),
        ];
}
