// Generated from the card store by `just card header`: notes go below the end marker.
//! Emrakul, the Exigent Doom {10}
//! Legendary Creature — Eldrazi, 12/12
//!
//! When you cast this spell, untap all lands you control.
//! Flying, trample
//! Ward—Sacrifice three permanents.
//! {3}, Exile this card from your hand: Target land gains "{T}: Add {C}{C}" until this card is cast
//! from exile. You may cast this card for as long as it remains exiled.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EmrakulTheExigentDoom
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::triggered(&Trigger::CAST)
            .on_the_stack()
            .effect(&Effect::Untap(permanents(Filter::All(&[land(), yours()])))),
        Ability::ward(Cost::of_parts(&[CostPart::sacrifice_n(Filter::Any, 3)])),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::EXILE]))
            .in_hand()
            .target(&TargetSpec::permanent(land()))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::grant(0)],
                    Duration::UntilThisCardCastFromExile,
                ),
                permit_cast(
                    you(),
                    Objects::ThisIn(Zone::Exile),
                    Duration::Indefinite,
                    CastTerms::PLAIN,
                ),
            ])),
    ])
    .grants(&[Ability::tap_for_mana(ManaSet::of(ManaColor::Colorless, 2))])
    .card();
