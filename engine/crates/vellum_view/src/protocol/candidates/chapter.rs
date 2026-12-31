//! What the chapters a Saga with read ahead may start on are called.

use vellum_engine::{Decision, GameTable, Layout, Observation};

/// The chapter at `number` of the Saga that `d` is about, as its card says it: "II — Create a
/// 1/1 white Bird creature token with flying." For a Saga that enters as a copy, `d` is about the
/// one it copies. Only the symbol where no object that the players see prints the chapter.
pub fn chapter_label<L: Layout>(
    t: &GameTable,
    obs: Observation<'_, L>,
    d: &Decision<L>,
    number: u8,
) -> Option<String> {
    let (card, face) = obs.copiable(d.about.one_per_stack().sole()?)?.record(t);
    Some(vellum_card_text::render_chapter(t.def(card), face, number))
}
