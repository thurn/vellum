// Generated from the card store by `just card header`: notes go below the end marker.
//! Firbolg Flutist {4}{R}{R}
//! Creature — Giant Bard, 4/4
//!
//! Enthralling Performance — When this creature enters, gain control of target creature you don't
//! control until end of turn. Untap it. It gains haste and myriad until end of turn. (Whenever it
//! attacks, for each opponent other than defending player, you may create a token copy that's
//! tapped and attacking that player or a planeswalker they control. Exile the tokens at end of
//! combat.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FirbolgFlutist
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::Not(&yours()),
        ])))
        .effect(&sequence(&[
            modify(target(), &[Modification::Control], Duration::EndOfTurn),
            Effect::Untap(target()),
            modify(
                target(),
                &[
                    Modification::AddKeywords(Keywords::HASTE),
                    Modification::grant(0),
                ],
                Duration::EndOfTurn,
            ),
        ]))])
    .grants(&[Ability::myriad()])
    .flavor_words(&[FlavorWord::new(0, "Enthralling Performance")])
    .card();
