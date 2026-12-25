// Generated from the card store by `just card header`: notes go below the end marker.
//! Sevinne's Reclamation {2}{W}
//! Sorcery
//!
//! Return target permanent card with mana value 3 or less from your graveyard to the battlefield.
//! If this spell was cast from a graveyard, you may copy this spell and may choose a new target for
//! the copy.
//! Flashback {4}{W} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SevinnesReclamation
    .abilities(&[Ability::spell()
        .target(&TargetSpec::graveyard_card(Filter::All(&[
            Filter::Types(Types::PERMANENT),
            yours(),
            Filter::stat(Stat::ManaValue, Comparison::AtMost, StatValue::Number(3)),
        ])))
        .effect(&sequence(&[
            return_to_battlefield(target()),
            if_then(
                Condition::CastFrom(Objects::This, Zone::Graveyard),
                &may(
                    you(),
                    &Effect::CopySpell {
                        spells: Objects::This,
                        count: Amount::Fixed(1),
                        except: None,
                        new_targets: true,
                        controller: Players::You,
                    },
                ),
            ),
        ]))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{4}{W}"),
        parts: &[],
    }])
    .card();
