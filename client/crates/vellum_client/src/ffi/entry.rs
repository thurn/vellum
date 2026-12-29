//! The app exports the native symbols. The reusable client instantiates the same
//! signatures for Rust tests with an empty mode factory.

/// Bind the host entry points to the final assembly's mode factory.
#[macro_export]
macro_rules! client_constructors {
    ($modes:expr $(, $export:meta)?) => {
        #[allow(unsafe_code)]
        mod constructors {
            use $crate::ffi::{VellumClient, VellumConfig, prepare, start_from_config};
            use std::ffi::c_char;
            #[cfg(target_os = "android")]
            use $crate::ffi::{create_android, jni_sys::{JNIEnv, jfloat, jlong, jobject, jstring}};

            fn modes() -> $crate::session::ModeFactory {
                $modes
            }

            /// Starts the app: replaying `config->fixture`, or a live game when it is NULL. Reads only
            /// `config->size` bytes of the config, and takes the fields after them as zero. Returns NULL,
            /// after writing why to the error log, when the config is NULL, its mode names nothing, the
            /// recording cannot be read, or starting panics.
            ///
            /// With `VELLUM_MODE_COMPUTER`, the app is the whole desktop app (`VellumClient::new`). The state
            /// in `config->handoff` is taken over before the first frame. When `version_dir` is set in
            /// desktop mode, `version_dir/card-store.tsv` is loaded before starting the client (a missing or
            /// unreadable file returns NULL), and audio files are found in `version_dir/audio`.
            ///
            /// # Safety
            ///
            /// `config` must be NULL or point to `config->size` readable bytes of a `VellumConfig`, whose
            /// strings are NULL (where allowed) or valid, NUL-terminated and UTF-8 for the length of the
            /// call, and whose `wake`, if not NULL, may be called with `context` from any thread for as
            /// long as the app lives.
            $(#[$export])?
            pub unsafe extern "C" fn vellum_client_new(config: *const VellumConfig) -> *mut VellumClient {
                // SAFETY: the caller's promise about config; no language pointer was supplied.
                unsafe { start_from_config(modes(), config, std::ptr::null(), false, false, None) }
            }

            /// Starts the shipped desktop app with its system language already applied.
            ///
            /// # Safety
            ///
            /// The promises of `vellum_client_new` apply. `language` must be NULL or a NUL-terminated
            /// UTF-8 language tag readable for the duration of the call.
            $(#[$export])?
            pub unsafe extern "C" fn vellum_client_new_with_language(
                config: *const VellumConfig,
                language: *const std::ffi::c_char,
            ) -> *mut VellumClient {
                // SAFETY: the caller's promises, passed on.
                unsafe { start_from_config(modes(), config, language, true, false, None) }
            }

            /// Starts a mobile app with the release serial recorded by its bundle. Zero means unknown.
            ///
            /// # Safety
            /// As for `vellum_client_new`.
            $(#[$export])?
            pub unsafe extern "C" fn vellum_client_new_with_release_serial(
                config: *const VellumConfig,
                serial: u64,
            ) -> *mut VellumClient {
                // SAFETY: the caller's promise about config; no language pointer was supplied.
                unsafe {
                    start_from_config(
                        modes(),
                        config,
                        std::ptr::null(),
                        false,
                        false,
                        (serial != 0).then_some(serial),
                    )
                }
            }

            /// Starts a replacement without access to the native window.
            ///
            /// # Safety
            /// As for `vellum_client_new_with_language`. The host transfers the returned
            /// pointer to the display thread before attaching a native window.
            $(#[$export])?
            pub unsafe extern "C" fn vellum_client_prepare(
                config: *const VellumConfig,
                language: *const c_char,
                width: u32,
                height: u32,
                scale: f32,
                tier: u32,
            ) -> *mut VellumClient {
                // SAFETY: The host supplies the pointers described above.
                unsafe { prepare(modes(), config, language, width, height, scale, tier) }
            }

            #[cfg(target_os = "android")]
            /// `vellum_client_new`, with the recording's name or null for a live game, the app's files folder,
            /// the stand-in agent or null, the display's highest rate, an object whose `void wake()`
            /// asks for a frame soon, the recovery reason or null, and the device's model (or null) and
            /// physical memory in bytes (or 0), which analytics events carry. Returns the app as a `long`,
            /// or 0.
            ///
            /// # Safety
            ///
            /// Called by the JVM with its environment, live strings (the fixture and stand-in may be
            /// null) and a live waker.
            #[allow(non_snake_case)]
            $(#[$export])?
            pub unsafe extern "C" fn Java_com_playvellum_Native_create(
                env: *mut JNIEnv,
                this: jobject,
                fixture: jstring,
                data_dir: jstring,
                stand_in: jstring,
                stand_in_deck: jstring,
                stand_in_opponent: jstring,
                stand_in_seed: jlong,
                display_hz: jfloat,
                waker: jobject,
                recovery_reason: jstring,
                device_model: jstring,
                memory_bytes: jlong,
            ) -> jlong {
                // SAFETY: The host supplies the pointers described above.
                unsafe {
                    create_android(
                        modes(), env, this, fixture, data_dir, stand_in, stand_in_deck,
                        stand_in_opponent, stand_in_seed, display_hz, waker, recovery_reason,
                        device_model, memory_bytes,
                    )
                }
            }
        }
        pub use constructors::*;
    };
}

client_constructors!(crate::session::ModeFactory::default());
