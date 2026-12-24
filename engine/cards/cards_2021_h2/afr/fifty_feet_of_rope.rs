// Generated from the card store by `just card header`: notes go below the end marker.
//! Fifty Feet of Rope {1}
//! Artifact
//!
//! Climb Over — {T}: Target Wall can't block this turn.
//! Tie Up — {3}, {T}: Target creature doesn't untap during its controller's next untap step.
//! Rappel Down — {4}, {T}: Venture into the dungeon. Activate only as a sorcery. (Enter the first
//! room or advance to the next room.)
// End of the generated card header.
// Provisional (unread 3b992a9f2fd5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FiftyFeetOfRope
    .abilities(&[
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Subtype(Subtype::Wall),
            ))
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Block(target()),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            )),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&skip_next_untap(target())),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP]))
            .as_a_sorcery()
            .effect(&venture(you())),
    ])
    .flavor_words(&[
        FlavorWord::new(0, "Climb Over"),
        FlavorWord::new(1, "Tie Up"),
        FlavorWord::new(2, "Rappel Down"),
    ])
    .card()
    .creating(&[
        &crate::tafr::lost_mine_of_phandelver::CARD,
        &crate::tafr::dungeon_of_the_mad_mage::CARD,
        &crate::tafr::tomb_of_annihilation::CARD,
    ]);
