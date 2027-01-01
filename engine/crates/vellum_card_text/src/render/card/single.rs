//! The text of one ability, on its own or as its face words it.

use super::super::Ctx;
use super::super::words::capitalized;
use crate::ZoneSet;
use crate::ability::Ability;
use crate::definition::{CardDef, FaceIx};
use crate::words::Words;

/// One ability's rules text, for an ability with no card to read: it refers to itself as
/// "this spell" or "this permanent", and what it names by its place on a face (a delayed
/// or granted ability) renders as a marked placeholder.
pub fn render_ability(ability: &Ability) -> String {
    render_ability_read(ability, &Words::NONE)
}

/// [`render_ability`] with its color words and subtypes read through `words`.
pub fn render_ability_read(ability: &Ability, words: &Words) -> String {
    let mut ctx = Ctx::bare(ability.kind());
    ctx.words = *words;
    ctx.paragraph(ability)
}

/// [`render_ability`] as a face that records `wording` for it says it, for a test.
#[cfg(test)]
pub(in crate::render) fn render_worded(ability: &Ability, wording: crate::Wording) -> String {
    let mut ctx = Ctx::bare(ability.kind());
    ctx.recorded = Some(wording);
    ctx.paragraph(ability)
}

/// An ability that `face` of `def` grants, as the object that has it reads. "This creature" in it
/// is that object, so only a name in it is the granting card's (see CR 201.5a).
pub fn render_granted_ability(
    def: &CardDef,
    face: FaceIx,
    ability: &Ability,
    words: &Words,
) -> String {
    let mut ctx = Ctx::bare(ability.kind());
    def.face_name(face).clone_into(&mut ctx.name);
    if ability.zones() == ZoneSet::EXILE {
        // Only a card has an ability that works in exile alone.
        "this card".clone_into(&mut ctx.this);
    } else if backup_grants(def.face(face), ability) {
        crate::render::THIS_CREATURE.clone_into(&mut ctx.this);
    }
    ctx.words = *words;
    ctx.recorded = def.face(face).wording_of(ability);
    ctx.paragraph(ability)
}

/// Backup grants the printed ability to a creature, so its references to "this creature"
/// still read that way on the recipient ([CR 702.165a]): "If that's another creature, it
/// also gains the non-backup abilities of this creature printed below this one until end of
/// turn." Only the grants listed by the backup ability have that guarantee.
///
/// [CR 702.165a]: https://yawgatog.com/resources/magic-rules/#R702165a
fn backup_grants(face: &crate::Face, ability: &Ability) -> bool {
    face.abilities
        .iter()
        .filter_map(Ability::as_backup)
        .any(|(_, grants)| {
            grants.iter().any(|grant| {
                let crate::Modification::Grant(ix) = grant else {
                    return false;
                };
                face.grants
                    .get(ix.index())
                    .is_some_and(|listed| std::ptr::eq(listed, ability))
            })
        })
}

/// One ability of a face of `def` as its rules text, the way [`render_face`] writes it.
pub fn render_ability_of(def: &CardDef, face: FaceIx, ability: &Ability) -> String {
    render_ability_of_read(def, face, ability, &Words::NONE)
}

/// [`render_ability_of`] with its color words and subtypes read through `words` ([CR 612.1]).
///
/// [CR 612.1]: https://yawgatog.com/resources/magic-rules/#R6121
pub fn render_ability_of_read(
    def: &CardDef,
    face: FaceIx,
    ability: &Ability,
    words: &Words,
) -> String {
    let mut ctx = Ctx::of_face(def.face(face), def.face_name(face));
    ctx.words = *words;
    ctx.of_card(def);
    ctx.paragraph(ability)
}

/// One part of the cost of `ability` of `face`, as an instruction in its rules text: "Sacrifice
/// a creature", "Pay 2 life". None for a part the printed cost doesn't write.
pub fn render_activation_part(
    def: &CardDef,
    face: FaceIx,
    ability: &Ability,
    part: crate::CostPart,
) -> Option<String> {
    let granted = def
        .face(face)
        .grants
        .iter()
        .any(|g| std::ptr::eq(g, ability));
    let mut ctx = if granted {
        // "This permanent" is whatever has the granted ability, not the granting card.
        let mut ctx = Ctx::bare(ability.kind());
        def.face_name(face).clone_into(&mut ctx.name);
        ctx
    } else {
        let mut ctx = Ctx::of_face(def.face(face), def.face_name(face));
        ctx.of_card(def);
        ctx
    };
    ctx.ability = Some(*ability);
    ctx.cost_part(part).map(|text| capitalized(&text))
}

/// An ability as printed on its face, with the mana a particular activation costs.
pub fn render_activation_of(
    def: &CardDef,
    face: FaceIx,
    ability: &Ability,
    words: &Words,
    mana: crate::ManaCost,
) -> String {
    let mut ctx = Ctx::of_face(def.face(face), def.face_name(face));
    ctx.words = *words;
    ctx.of_card(def);
    ctx.recorded = def.face(face).wording_of(ability);
    ctx.mana_totaled = true;
    ctx.paragraph(&ability.with_mana_cost(mana))
}
