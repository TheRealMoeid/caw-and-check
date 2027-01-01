//! Dedicated Web Worker entry for the Caw & Check engine.
//!
//! This gate establishes worker packaging and the transport contract only. It
//! sends a typed ready handshake and, behind the test-only `transport-probe`
//! feature, echoes synthetic transport fixtures. It deliberately contains no
//! chess search handler yet.

#[cfg(target_arch = "wasm32")]
mod browser {
    use caw_and_check_engine_protocol::PROTOCOL_VERSION;
    use caw_and_check_engine_wire::{
        WireEnvelope, WireErrorCode, WireKind, codec::decode, codec::encode,
    };
    use wasm_bindgen::prelude::*;
    use wasm_bindgen::{JsCast, closure::Closure};
    use web_sys::{DedicatedWorkerGlobalScope, MessageEvent};

    fn post(scope: &DedicatedWorkerGlobalScope, envelope: &WireEnvelope) {
        if let Ok(value) = encode(envelope) {
            let _ = scope.post_message(&value);
        }
    }

    fn error(code: WireErrorCode, message: impl Into<String>) -> WireEnvelope {
        WireEnvelope::error(code, message)
    }

    fn respond(scope: &DedicatedWorkerGlobalScope, raw: JsValue) {
        let envelope = match decode::<WireEnvelope>(raw) {
            Ok(envelope) => envelope,
            Err(_) => {
                post(
                    scope,
                    &error(WireErrorCode::MalformedMessage, "message did not decode"),
                );
                return;
            }
        };

        if !envelope.has_supported_version() {
            post(
                scope,
                &error(
                    WireErrorCode::UnsupportedWireVersion,
                    "unsupported worker transport version",
                ),
            );
            return;
        }

        let response = match envelope.kind {
            WireKind::SearchRequest => {
                #[cfg(feature = "transport-probe")]
                {
                    match envelope.request.as_ref() {
                        Some(request) => {
                            caw_and_check_engine_wire::transport_probe_response(request)
                        }
                        None => error(
                            WireErrorCode::MalformedMessage,
                            "search request payload is missing",
                        ),
                    }
                }
                #[cfg(not(feature = "transport-probe"))]
                {
                    error(
                        WireErrorCode::UnsupportedMessage,
                        "engine search is not implemented in this worker build",
                    )
                }
            }
            WireKind::Ready | WireKind::SearchResponse | WireKind::Error => error(
                WireErrorCode::UnsupportedMessage,
                "message kind is not accepted by the worker",
            ),
        };
        post(scope, &response);
    }

    /// Initializes the worker and installs its single message handler.
    pub fn main() {
        console_error_panic_hook::set_once();
        let scope: DedicatedWorkerGlobalScope = js_sys::global().unchecked_into();

        let onmessage = Closure::<dyn FnMut(MessageEvent)>::new(move |event: MessageEvent| {
            respond(&scope, event.data());
        });
        let worker_scope: DedicatedWorkerGlobalScope = js_sys::global().unchecked_into();
        worker_scope.set_onmessage(Some(onmessage.as_ref().unchecked_ref()));
        onmessage.forget();

        let ready = WireEnvelope::ready();
        debug_assert_eq!(ready.protocol_version, Some(PROTOCOL_VERSION));
        post(&worker_scope, &ready);
    }
}

fn main() {
    #[cfg(target_arch = "wasm32")]
    browser::main();
}
