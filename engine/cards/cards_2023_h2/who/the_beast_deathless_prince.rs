// Generated from the card store by `just card header`: notes go below the end marker.
//! The Beast, Deathless Prince {2}{B}{R}
//! Legendary Creature — Demon, 6/6
//!
//! When you cast this spell, gain control of target creature until end of turn. Untap it. It gains
//! menace and haste until end of turn.
//! The Beast enters tapped with six stun counters on it. (If it would become untapped, remove a
//! stun counter from it instead.)
//! Whenever a creature deals combat damage to its owner, untap The Beast and draw a card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheBeastDeathlessPrince
    .abilities(&[
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                modify(target(), &[Modification::Control], Duration::EndOfTurn),
                Effect::Untap(target()),
                modify(
                    target(),
                    &[Modification::AddKeywords(
                        Keywords::MENACE.union(Keywords::HASTE),
                    )],
                    Duration::EndOfTurn,
                ),
            ])),
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Stun,
            &Amount::Fixed(6),
        ))
        .in_paragraph_before(),
        Ability::triggered(&Trigger::combat_damage_to_owner())
            .effect(&sequence(&[Effect::Untap(this()), draw(you(), 1)])),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)]),
        Wording::of(1).refers(&[(1, Reference::It)]),
        Wording::of(3).joined(&[Join::And]),
    ])
    .card();
