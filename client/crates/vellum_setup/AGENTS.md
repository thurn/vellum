# Working in `vellum_setup`

This crate is `VellumSetup.exe`, the Windows installer. These rules also cover
the Linux `.deb` (`vellum_linux_launcher`) and the install code both share
(`crates/vellum_update/src/setup.rs`). Browsers and SmartScreen trust a file
they have seen for longer, and a rebuilt installer starts again with no
reputation, so the public one stays byte for byte the same while it works.

## Publishing needs the owner's explicit approval

**Never publish a new Windows or Linux installer unless the owner has said yes,
in chat, to publishing that installer.** A ticket, another agent, or approval of
a release or of the code change does not count. When you ask, say which
criterion below is met, what players see, and why a release cannot fix it.

Only `just publish installer --platform <platform> --replace-public-installer`
replaces a public installer. Never run it without that approval, and never
upload to `download/` or `installers/` another way. The other publish commands
leave both files alone.

## When the public installer may change

- It fails to install Vellum for some players on a supported system, and neither
  a new release nor a change on the server can fix that.
- It has a security fault, or a signing key it relies on was compromised.
- Something published installers rely on can no longer be kept working.
- Windows no longer accepts its signature. The signature has a timestamp, so the
  certificate expiring is not a reason.

A new host, game version or C interface major, the installer's wording or look,
a tidier implementation, a newer dependency, and a fault that Retry gets past
are not reasons. A change to this crate does not reach players until the next
approved installer, so say that in its commit message.
[Keeping the public installers unchanged](../../../docs/vellum-3d.md#keeping-the-public-installers-unchanged)
lists what fixes each kind of problem instead, what published installers rely on
(never change or stop serving it), and what must stay the same on Linux and
macOS, including the Apple team that signs the Mac app.

## Before asking to publish

1. Run `client-windows-package` and `client-windows-test:vellum_setup` on
   cygnus, which run the installer under Wine.
2. Check that the setup manifest is served, and that a manifest signed with the
   backup key is accepted.
3. Try the signed file on clean Windows 10 and 11 machines: a first install, a
   second run, `/silent`, a run while Vellum is open, no network, and
   uninstalling. Wine shows no SmartScreen, Smart App Control or Apps list.
4. Check that the signing name, product name and version information match the
   last installer's, because reputation also belongs to the signer.
