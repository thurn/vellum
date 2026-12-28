// Generated from the card store by `just card header`: notes go below the end marker.
//! Brain Gorgers {3}{B}
//! Creature — Zombie, 4/2
//!
//! When you cast this spell, any player may sacrifice a creature of their choice. If a player does,
//! counter Brain Gorgers.
//! Madness {1}{B} (If you discard this card, discard it into exile. When you do, cast it for its
//! madness cost or put it into your graveyard.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrainGorgers
    .abilities(&[
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .effect(&for_each_player(
                each_player(),
                &sequence(&[
                    may_pay_cost(that_player(), Cost::part(&CostPart::sacrifice(creature()))),
                    if_then(Condition::Did, &counter(this())),
                ]),
            )),
        Ability::madness(),
    ])
    .casting(&[CastingOption::Madness(mana("{1}{B}"))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GORGERS: &str = "Brain Gorgers";

    pub const SCENARIOS: &[Scenario] = &[
        // The caster has no creature, so only the opponent is asked (CR 118.3).
        Scenario::new("Brain Gorgers is countered by an opponent's sacrifice")
            .battlefield(P0, &[Card::Swamp; 4])
            .hand(P0, &[GORGERS])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.casts(GORGERS),
                Resolve,
                THEM.picks_up_to(Prop::Vanilla),
                THEM.has_cards(Zone::Graveyard, 1),
                ME.has_cards(Zone::Graveyard, 1),
            ]),
        Scenario::new("Brain Gorgers: two opponents each sacrifice a creature")
            .seats(3)
            .battlefield(P0, &[Card::Swamp; 4])
            .hand(P0, &[GORGERS])
            .battlefield(P1, &[Prop::Vanilla])
            .battlefield(P2, &[Prop::Vanilla])
            .actions(&[
                ME.casts(GORGERS),
                Resolve,
                THEM.picks_up_to(Prop::Vanilla),
                Player(P2).picks_up_to(Prop::Vanilla),
                THEM.has_cards(Zone::Graveyard, 1),
                Player(P2).has_cards(Zone::Graveyard, 1),
                ME.has_cards(Zone::Graveyard, 1),
            ]),
    ];
}
