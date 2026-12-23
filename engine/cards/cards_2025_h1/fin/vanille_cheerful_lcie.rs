// Generated from the card store by `just card header`: notes go below the end marker.
//! Vanille, Cheerful l'Cie {3}{G}
//! Legendary Creature — Human Cleric, 3/2
//!
//! When Vanille enters, mill two cards, then return a permanent card from your graveyard to your
//! hand.
//! At the beginning of your first main phase, if you both own and control Vanille and a creature
//! named Fang, Fearless l'Cie, you may pay {3}{B}{G}. If you do, exile them, then meld them into
//! Ragnarok, Divine Deliverance.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MILL_THEN_RETURN: Effect = sequence(&[
    mill(you(), 2),
    choose(
        you(),
        cards_in(
            Zone::Graveyard,
            &Players::You,
            Filter::Types(Types::PERMANENT),
        ),
        Prompt::new(Purpose::Choose).most(1),
    ),
    return_to_hand(those()),
]);

static MELD: Effect = sequence(&[
    may_pay(you(), mana("{3}{B}{G}")),
    if_then(if_you_do(), &meld(creature())),
]);

pub static CARD: CardDef = card_with_shape(
    Card::VanilleCheerfulLcie,
    PrintedShape::VanilleCheerfulLcie,
    &[Printed::VanilleCheerfulLcie.abilities(&[
        when_enters(&MILL_THEN_RETURN),
        Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::You))
            .only_if(&own_and_control_meld_pair(creature()))
            .effect(&MELD),
    ])],
);
