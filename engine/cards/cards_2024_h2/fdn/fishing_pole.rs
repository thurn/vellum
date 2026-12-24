// Generated from the card store by `just card header`: notes go below the end marker.
//! Fishing Pole {1}
//! Artifact — Equipment
//!
//! Equipped creature has "{1}, {T}, Tap Fishing Pole: Put a bait counter on Fishing Pole."
//! Whenever equipped creature becomes untapped, remove a bait counter from this Equipment. If you
//! do, create a 1/1 blue Fish creature token.
//! Equip {2} ({2}: Attach to target creature you control. Equip only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static FISH: CardDef = Token::FishToken.card();

pub static CARD: CardDef = Printed::FishingPole
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::triggered(&Trigger::becomes_untapped(vellum_card::Subject::AttachedTo)).effect(
            &sequence(&[
                remove_counters(this(), CounterKind::Bait, 1),
                if_then(Condition::Did, &create_tokens(you(), &FISH, 1)),
            ]),
        ),
        Ability::equip(mana("{2}")),
    ])
    .grants(&[Ability::activated(Cost::of(
        mana("{1}"),
        &[CostPart::TAP, CostPart::tap_granter()],
    ))
    .effect(&add_counters(granter(), CounterKind::Bait, 1))])
    .card()
    .creating(&[&FISH]);
