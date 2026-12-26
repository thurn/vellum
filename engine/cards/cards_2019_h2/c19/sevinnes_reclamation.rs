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
// Provisional (rulings, ui): `just set debt` says what is left to settle.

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

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPELL: &str = Card::SevinnesReclamation;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Sevinne's Reclamation cast with flashback copies itself to return a second land",
    )
    .battlefield(P0, &[Card::Plains; 5])
    .graveyard(P0, &[SPELL, Card::Forest, Card::Island])
    .actions(&[
        Action::Cast {
            player: P0,
            card: SPELL,
            face: FaceIx::FRONT,
            costs: Castings::only(0),
        },
        ME.targets(Card::Forest),
        Resolve,
        ME.yes(),
        ME.targets(Card::Island),
        ME.controls(Card::Forest, 1),
        ME.has(Zone::Exile, SPELL, 1),
        stack(1),
        Resolve,
        ME.controls(Card::Island, 1),
        stack(0),
    ])];
}
