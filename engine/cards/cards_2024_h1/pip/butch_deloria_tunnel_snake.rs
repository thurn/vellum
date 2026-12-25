// Generated from the card store by `just card header`: notes go below the end marker.
//! Butch DeLoria, Tunnel Snake {1}{B}
//! Legendary Creature — Human Rogue, 2/2
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Tunnel Snakes Rule! — Whenever Butch DeLoria attacks, it gets +1/+1 until end of turn for each
//! other Rogue and/or Snake you control.
//! {1}{B}: Put a menace counter on another target creature. It becomes a Rogue in addition to its
//! other types.
// End of the generated card header.
// Provisional (unread a762aaec7a6b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ButchDeloriaTunnelSnake
    .keywords(Keywords::MENACE)
    .abilities(&[
        whenever_attacks(&modify(
            this(),
            &[Modification::plus_pt_by(
                &Amount::Count(&Objects::Other(&permanents(Filter::AnyOf(&[
                    Filter::All(&[
                        Filter::Subtype(Subtype::Rogue),
                        Filter::Whose(&Players::You),
                    ]),
                    Filter::All(&[
                        Filter::Subtype(Subtype::Snake),
                        Filter::Whose(&Players::You),
                    ]),
                ])))),
                &Amount::Count(&Objects::Other(&permanents(Filter::AnyOf(&[
                    Filter::All(&[
                        Filter::Subtype(Subtype::Rogue),
                        Filter::Whose(&Players::You),
                    ]),
                    Filter::All(&[
                        Filter::Subtype(Subtype::Snake),
                        Filter::Whose(&Players::You),
                    ]),
                ])))),
            )],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{1}{B}")))
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).other())
            .effect(&sequence(&[
                add_counters(target(), CounterKind::Menace, 1),
                modify(
                    target(),
                    &[Modification::AddSubtype(Subtype::Rogue)],
                    Duration::Indefinite,
                ),
            ])),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).refers(&[(0, Reference::It)]),
    ])
    .flavor_words(&[FlavorWord::new(0, "Tunnel Snakes Rule!")])
    .card();
