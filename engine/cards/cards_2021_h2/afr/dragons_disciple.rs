// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragon's Disciple {1}{W}
//! Creature — Human Monk, 1/3
//!
//! As this creature enters, you may reveal a Dragon card from your hand. If you do or if you
//! control a Dragon, this creature enters with a +1/+1 counter on it.
//! Dragons you control have ward {1}. (Whenever a Dragon you control becomes the target of a spell
//! or ability an opponent controls, counter it unless that player pays {1}.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DragonsDisciple
    .abilities(&[
        Ability::replacing(&Replacement::counter_if_reveal_or_control(
            &Filter::Subtype(Subtype::Dragon),
            CounterKind::PlusOne,
            1,
        )),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Dragon),
            ])),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::ward(Cost::mana(mana("{1}")))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DISCIPLE: &str = Card::DragonsDisciple;
    const DRAGON: &str = Card::RedDragon;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("revealing a Dragon card has it enter with a counter")
            .interaction(&[DRAGON])
            .battlefield(P0, &[Card::Plains, Card::Plains])
            .hand(P0, &[DISCIPLE, DRAGON])
            .actions(&[
                ME.casts(DISCIPLE),
                Resolve,
                ME.picks_up_to(DRAGON),
                ME.pt(DISCIPLE, 2, 4),
                ME.has(Zone::Hand, DRAGON, 1),
            ]),
        Scenario::new("a player who declines to reveal gets no counter")
            .interaction(&[DRAGON])
            .battlefield(P0, &[Card::Plains, Card::Plains])
            .hand(P0, &[DISCIPLE, DRAGON])
            .actions(&[
                ME.casts(DISCIPLE),
                Resolve,
                ME.done_picking(),
                ME.pt(DISCIPLE, 1, 3),
            ]),
        // No question is asked of a player who already controls a Dragon.
        Scenario::new("a Dragon on the battlefield gives it one counter")
            .interaction(&[DRAGON])
            .battlefield(P0, &[DRAGON, Card::Plains, Card::Plains])
            .hand(P0, &[DISCIPLE])
            .actions(&[ME.casts(DISCIPLE), Resolve, ME.pt(DISCIPLE, 2, 4)]),
    ];
}
