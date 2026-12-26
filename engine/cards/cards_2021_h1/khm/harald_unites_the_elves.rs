// Generated from the card store by `just card header`: notes go below the end marker.
//! Harald Unites the Elves {2}{B}{G}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Mill three cards. You may put an Elf or Tyvar card from your graveyard onto the battlefield.
//! II — Put a +1/+1 counter on each Elf you control.
//! III — Whenever an Elf you control attacks this turn, target creature an opponent controls gets
//! -1/-1 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ELF_YOU_CONTROL: Filter =
    Filter::All(&[Filter::Subtype(Subtype::Elf), Filter::Whose(&Players::You)]);

pub static CARD: CardDef = Printed::HaraldUnitesTheElves
    .abilities(&[
        Ability::chapter(1).effect(&sequence(&[
            mill(you(), 3),
            sequence(&[
                may_choose(
                    you(),
                    cards_in(
                        Zone::Graveyard,
                        &you(),
                        Filter::AnyOf(&[
                            Filter::Subtype(Subtype::Elf),
                            Filter::Subtype(Subtype::Tyvar),
                        ]),
                    ),
                    Prompt::new(Purpose::Choose)
                        .most(1)
                        .places(Place::Battlefield, Place::None),
                ),
                put_onto_battlefield(&onto_battlefield(those())),
            ]),
        ])),
        Ability::chapter(2).effect(&add_counters(
            permanents(ELF_YOU_CONTROL),
            CounterKind::PlusOne,
            1,
        )),
        Ability::chapter(3).effect(&grant_trigger(3)),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Attacks,
                    vellum_card::Subject::A(ELF_YOU_CONTROL),
                )
                .until(Duration::EndOfTurn)
            },
        )
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[creature(), Filter::Whose(&Players::EachOpponent)]),
        ))
        .effect(&modify(
            target(),
            &[Modification::ModifyPt(-1, -1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
