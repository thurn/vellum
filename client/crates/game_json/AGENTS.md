# Working in `game_json`

This crate reads and writes the protocol's values as JSON for recordings and
stories. The header of `src/lib.rs` says why it is a crate of its own: a direct
`serde_json` call on a protocol type compiles that type's whole reader again in
the crate that makes the call.

To read another protocol type in the client, add a line to `from_values!` (from
a JSON value) or `from_text!` (from text) and call the new function. Keep every
function free of type parameters, since a generic one is compiled in its caller.
