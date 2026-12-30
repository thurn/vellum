// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghyrson Starn, Kelermorph {1}{U}{R}
//! Legendary Creature — Tyranid Human, 3/2
//!
//! Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls,
//! counter it unless that player pays {2}.)
//! Three Autostubs — Whenever another source you control deals exactly 1 damage to a permanent or
//! player, Ghyrson Starn deals 2 damage to that permanent or player.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::GhyrsonStarnKelermorph
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::triggered(&Trigger::deals_exactly_to_each(
            Subject::Another(yours()),
            1,
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::DAMAGED,
            amount: Amount::Fixed(2),
        }),
    ])
    .flavor_words(&[FlavorWord::new(1, "Three Autostubs")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GHYRSON: &str = Card::GhyrsonStarnKelermorph;
    const ONE_EACH: &str = Card::EndTheFestivities;
    const PING: &str = Card::Geistflame;

    /// Its triggered ability, one trigger of several.
    const AUTOSTUBS: Pick = Pick::Trigger {
        card: GHYRSON,
        ability: 1,
    };

    pub const SCENARIOS: &[Scenario] = &[
        // The 2/2 and the planeswalker with 3 loyalty survive 1 damage but not 2 more, and the
        // planeswalker's controller is dealt nothing in its place.
        Scenario::new("Ghyrson damages each permanent and player that one spell dealt 1 damage")
            .interaction(&[ONE_EACH])
            .battlefield(P0, &[GHYRSON, Card::Mountain])
            .battlefield(P1, &[Prop::GreenCreature, Prop::Planeswalker])
            .hand(P0, &[ONE_EACH])
            .actions(&[
                ME.casts(ONE_EACH),
                Resolve,
                ME.answers(DecisionKind::TriggerOrder, AUTOSTUBS),
                ME.answers(DecisionKind::TriggerOrder, AUTOSTUBS),
                stack(3),
                Resolve,
                Resolve,
                Resolve,
                stack(0),
                THEM.life(17),
                THEM.controls(Prop::GreenCreature, 0),
                THEM.controls(Prop::Planeswalker, 0),
            ]),
        Scenario::new("an opponent's 1 damage doesn't trigger Ghyrson")
            .interaction(&[PING])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[GHYRSON])
            .battlefield(P1, &[Card::Mountain])
            .hand(P1, &[PING])
            .actions(&[
                THEM.casts(PING),
                THEM.targets_player(ME),
                Resolve,
                ME.life(19),
                stack(0),
            ]),
    ];
}
