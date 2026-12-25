// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul of Emancipation {4}{G}{W}{U}
//! Creature — Avatar, 5/7
//!
//! When this creature enters, destroy up to three other target nonland permanents. For each of
//! those permanents, its controller creates a 3/3 white Angel creature token with flying.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ANGEL: CardDef = Token::AngelToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::SoulOfEmancipation
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::up_to(3, TargetKind::Permanent, nonland()).other())
        .effect(&sequence(&[
            destroy(target()),
            for_each_object(
                target(),
                &create_tokens(controller_of(Objects::Each), &ANGEL, 1),
            ),
        ]))])
    .card()
    .creating(&[&ANGEL]);
