// Generated from the card store by `just card header`: notes go below the end marker.
//! Rakish Revelers {2}{R}{G}{W}
//! Creature — Elf Druid Rogue, 5/3
//!
//! When this creature enters, create a 1/1 green and white Citizen creature token.
//! {2}, Exile this card from your hand: Target land gains "{T}: Add {R}, {G}, or {W}" until this
//! card is cast from exile. You may cast this card for as long as it remains exiled.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Rakish Revelers
static CITIZEN: CardDef = Token::CitizenToken.card();

pub static CARD: CardDef = Printed::RakishRevelers
    .abilities(&[
        when_enters(&create_tokens(you(), &CITIZEN, 1)),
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
        colors: 0b1_1001,
        amount: 1,
    })])
    .card()
    .creating(&[&CITIZEN]);
