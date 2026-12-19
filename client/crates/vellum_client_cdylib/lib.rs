//! Exports `vellum_client`'s C interface from a dynamic library. A `cdylib` exports every
//! `#[no_mangle]` function of the crates it links, and naming a crate here makes rustc link it.
//! `vellum_host` is a dependency only for its features (the manifest says why).

use vellum_client as _;
use vellum_host as _;
