//! Test-only browser transport probes.
//!
//! These exports exist only in builds compiled with the `transport-probe`
//! feature. Production app bundles neither expose them nor include the probe
//! response handler in the worker.

use std::cell::RefCell;

use caw_and_check_engine_wire::{
    TRANSPORT_PROBE_CASE_COUNT, WireEnvelope, codec, transport_probe_envelope,
    transport_probe_request, transport_probe_response,
};
use wasm_bindgen::JsValue;
use wasm_bindgen::prelude::*;

use super::worker::{EngineWorkerState, WorkerEngine, WorkerEvent};

thread_local! {
    static PROBE_SERVICE: RefCell<Option<WorkerEngine>> = const { RefCell::new(None) };
}

/// Keeps this feature-gated module linked into the probe test binary.
///
/// The browser probe exports are not called by the ordinary application, so
/// the binary references this function under the same feature to retain them.
pub fn link_probe() {}

/// Starts the production worker service for a packaging smoke test.
///
/// `on_event` receives short diagnostic strings:
/// `ready:<wire>:<protocol>`, `message`, or `failure:<detail>`.
#[wasm_bindgen(js_name = engineWorkerProbeStart)]
pub fn engine_worker_probe_start(on_event: js_sys::Function) -> Result<(), JsValue> {
    if PROBE_SERVICE.with(|slot| slot.borrow().is_some()) {
        return Err(JsValue::from_str("worker probe service already exists"));
    }

    let sink = move |event: WorkerEvent| {
        let text = match event {
            WorkerEvent::Ready {
                wire_version,
                protocol_version,
            } => format!("ready:{wire_version}:{protocol_version}"),
            WorkerEvent::Message(_) => "message".to_owned(),
            WorkerEvent::Failure(detail) => format!("failure:{detail}"),
        };
        let _ = on_event.call1(&JsValue::NULL, &JsValue::from_str(&text));
    };
    let service = WorkerEngine::new(sink);
    PROBE_SERVICE.with(|slot| *slot.borrow_mut() = Some(service));
    let result = PROBE_SERVICE.with(|slot| {
        slot.borrow()
            .as_ref()
            .expect("probe service was just stored")
            .start()
    });
    result.map_err(|message| JsValue::from_str(&message))
}

/// Returns the production worker service's current state label.
#[wasm_bindgen(js_name = engineWorkerProbeState)]
pub fn engine_worker_probe_state() -> String {
    PROBE_SERVICE.with(|slot| {
        slot.borrow()
            .as_ref()
            .map_or(EngineWorkerState::Absent, WorkerEngine::state)
            .as_str()
            .to_owned()
    })
}

/// Disposes and drops the production worker service used by the smoke test.
#[wasm_bindgen(js_name = engineWorkerProbeDispose)]
pub fn engine_worker_probe_dispose() {
    PROBE_SERVICE.with(|slot| {
        if let Some(service) = slot.borrow_mut().take() {
            service.dispose();
        }
    });
}

/// Encodes one boundary request through the main-side Rust codec.
///
/// The returned JavaScript envelope is intended to be inspected for `bigint`
/// values and posted directly to the worker without JSON conversion.
#[wasm_bindgen(js_name = transportProbeEncodeRequest)]
pub fn transport_probe_encode_request(index: u32) -> Result<JsValue, JsValue> {
    let envelope = transport_probe_envelope(index as usize)
        .ok_or_else(|| JsValue::from_str("transport probe index is out of range"))?;
    codec::encode(&envelope)
}

/// Decodes a raw worker response in Rust and compares it with the fixture.
///
/// Throws a JavaScript exception on any decode error or field mismatch.
#[wasm_bindgen(js_name = transportProbeDecodeResponse)]
pub fn transport_probe_decode_response(index: u32, raw: JsValue) -> Result<(), JsValue> {
    let request = transport_probe_request(index as usize)
        .ok_or_else(|| JsValue::from_str("transport probe index is out of range"))?;
    let actual: WireEnvelope = codec::decode(raw)
        .map_err(|error| JsValue::from_str(&format!("response decode failed: {error:?}")))?;
    let expected = transport_probe_response(&request);
    if actual == expected {
        Ok(())
    } else {
        Err(JsValue::from_str(
            "decoded response did not match the sent boundary request",
        ))
    }
}

/// Number of fixtures available to the browser transport probe.
#[wasm_bindgen(js_name = transportProbeCaseCount)]
pub fn transport_probe_case_count() -> u32 {
    TRANSPORT_PROBE_CASE_COUNT as u32
}
