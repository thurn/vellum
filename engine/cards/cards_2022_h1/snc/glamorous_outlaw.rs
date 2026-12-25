// Generated from the card store by `just card header`: notes go below the end marker.
//! Glamorous Outlaw {3}{U}{B}{R}
//! Creature — Vampire Rogue, 4/5
//!
//! When this creature enters, it deals 2 damage to each opponent and you scry 2.
//! {2}, Exile this card from your hand: Target land gains "{T}: Add {U}, {B}, or {R}" until this
//! card is cast from exile. You may cast this card for as long as it remains exiled.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlamorousOutlaw
    .abilities(&[
        when_enters(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Fixed(2),
            },
            scry(you(), 2),
        ])),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::EXILE]))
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
    .grants(&[Ability::tap_for_mana(ManaSet {
        colors: 0b0_1110,
        amount: 1,
    })])
    .wordings(&[Wording::of(0)
        .says_you()
        .joined(&[Join::And])
        .refers(&[(1, Reference::It)])])
    .card();
