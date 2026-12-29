// Generated from the card store by `just card header`: notes go below the end marker.
//! Sephiroth, Fallen Hero {3}{R}{W}
//! Legendary Creature — Human Avatar Soldier, 7/5
//!
//! Jenova Cells — Whenever Sephiroth attacks, you may put a cell counter on target creature. Until
//! end of turn, each modified creature you control has base power and toughness 7/5. (Equipment,
//! Auras you control, and counters are modifications.)
//! The Reunion — {3}, Sacrifice a modified creature: Return this card from your graveyard to the
//! battlefield tapped.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::SephirothFallenHero
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                may(you(), &add_counters(target(), CounterKind::Cell, 1)),
                modify(
                    permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::Modified,
                    ])),
                    &[Modification::SetBasePt(
                        &Amount::Fixed(7),
                        &Amount::Fixed(5),
                    )],
                    Duration::EndOfTurn,
                ),
            ])),
        Ability::activated(Cost::of(
            mana("{3}"),
            &[CostPart::sacrifice(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Modified,
            ]))],
        ))
        .in_graveyard()
        .effect(&put_onto_battlefield(&PutOnto {
            objects: this(),
            under: None,
            tapped: true,
            linked: false,
            attacking: None,
            counters: &[],
            changed: &[],
            attacking_if: None,
            counters_if: None,
        })),
    ])
    .flavor_words(&[
        FlavorWord::new(0, "Jenova Cells"),
        FlavorWord::new(1, "The Reunion"),
    ])
    .card();

