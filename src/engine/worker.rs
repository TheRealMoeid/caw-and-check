//! Lazy Web Worker service for the browser app.
//!
//! The service creates at most one dedicated module Worker, waits for its
//! typed ready handshake, permits one message in flight and exposes explicit
//! failure and disposal states. It never contains chess rules or game state.

use std::cell::RefCell;
use std::rc::{Rc, Weak};

use caw_and_check_engine_protocol::PROTOCOL_VERSION;
use caw_and_check_engine_wire::{WireEnvelope, WireKind, codec};
use wasm_bindgen::prelude::*;
use wasm_bindgen::{JsCast, closure::Closure};
use web_sys::{ErrorEvent, MessageEvent, Worker, WorkerOptions, WorkerType};

/// Root-relative path of Trunk's stable worker loader shim.
///
/// The documented deployment is a site root. Subpath deployment is not claimed.
pub const WORKER_LOADER_URL: &str = "/engine_worker_loader.js";

/// Lifecycle state of the browser worker service.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EngineWorkerState {
    /// No Worker has been requested yet.
    Absent,
    /// A Worker exists and has not yet sent its typed ready message.
    Starting,
    /// The Worker is initialized and waiting for a message.
    Ready,
    /// One message has been posted and its response is pending.
    Busy,
    /// Startup, transport or worker execution failed. A new service is needed.
    Failed,
    /// The Worker was deliberately terminated. It is never reused.
    Disposed,
}

impl EngineWorkerState {
    /// Stable lowercase label used by diagnostics and browser probes.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Absent => "absent",
            Self::Starting => "starting",
            Self::Ready => "ready",
            Self::Busy => "busy",
            Self::Failed => "failed",
            Self::Disposed => "disposed",
        }
    }
}

/// Typed events emitted by the worker service.
#[derive(Debug, Clone)]
pub enum WorkerEvent {
    /// The worker reported a compatible wire and protocol version.
    Ready {
        /// Transport envelope version reported by the worker.
        wire_version: u16,
        /// Engine protocol version reported by the worker.
        protocol_version: u16,
    },
    /// A decoded envelope arrived for the in-flight request.
    Message(WireEnvelope),
    /// The service failed and disposed its Worker.
    Failure(String),
}

struct Shared {
    worker: Option<Worker>,
    state: EngineWorkerState,
    sink: Rc<dyn Fn(WorkerEvent)>,
}

struct Handles {
    _onmessage: Closure<dyn FnMut(MessageEvent)>,
    _onerror: Closure<dyn FnMut(ErrorEvent)>,
    _onmessageerror: Closure<dyn FnMut(MessageEvent)>,
}

/// Lazy owner of one dedicated engine Worker.
///
/// The object may live in an ordinary browser service or controller. It must
/// not be stored in reactive `PlayState` signals.
pub struct WorkerEngine {
    shared: Rc<RefCell<Shared>>,
    handles: RefCell<Option<Handles>>,
}

impl WorkerEngine {
    /// Creates an inert service. No Worker exists until [`Self::start`].
    pub fn new(sink: impl Fn(WorkerEvent) + 'static) -> Self {
        Self {
            shared: Rc::new(RefCell::new(Shared {
                worker: None,
                state: EngineWorkerState::Absent,
                sink: Rc::new(sink),
            })),
            handles: RefCell::new(None),
        }
    }

    /// Current service state.
    pub fn state(&self) -> EngineWorkerState {
        self.shared.borrow().state
    }

    /// Creates the dedicated module Worker exactly once.
    ///
    /// A worker is not created by constructing this service or by loading the
    /// app. Calling this method is the lazy-loading boundary.
    pub fn start(&self) -> Result<(), String> {
        {
            let shared = self.shared.borrow();
            if shared.worker.is_some() || !matches!(shared.state, EngineWorkerState::Absent) {
                return Err(format!(
                    "cannot start engine worker from state {}",
                    shared.state.as_str()
                ));
            }
        }

        let options = WorkerOptions::new();
        options.set_type(WorkerType::Module);

        let weak_message = Rc::downgrade(&self.shared);
        let onmessage = Closure::<dyn FnMut(MessageEvent)>::new(move |event: MessageEvent| {
            handle_message(&weak_message, event.data());
        });

        let weak_error = Rc::downgrade(&self.shared);
        let onerror = Closure::<dyn FnMut(ErrorEvent)>::new(move |event: ErrorEvent| {
            let detail = if event.message().is_empty() {
                "engine worker reported an error".to_owned()
            } else {
                event.message()
            };
            fail(&weak_error, detail);
        });

        let weak_messageerror = Rc::downgrade(&self.shared);
        let onmessageerror =
            Closure::<dyn FnMut(MessageEvent)>::new(move |_event: MessageEvent| {
                fail(
                    &weak_messageerror,
                    "engine worker message could not be deserialized".to_owned(),
                );
            });

        let worker = match Worker::new_with_options(WORKER_LOADER_URL, &options) {
            Ok(worker) => worker,
            Err(error) => {
                let message = format!("could not create engine worker: {}", js_error_text(&error));
                self.mark_start_failed(message.clone());
                return Err(message);
            }
        };

        worker.set_onmessage(Some(onmessage.as_ref().unchecked_ref()));
        worker.set_onerror(Some(onerror.as_ref().unchecked_ref()));
        worker.set_onmessageerror(Some(onmessageerror.as_ref().unchecked_ref()));

        *self.handles.borrow_mut() = Some(Handles {
            _onmessage: onmessage,
            _onerror: onerror,
            _onmessageerror: onmessageerror,
        });
        let mut shared = self.shared.borrow_mut();
        shared.worker = Some(worker);
        shared.state = EngineWorkerState::Starting;
        Ok(())
    }

    /// Posts one envelope after the worker is ready and no message is pending.
    pub fn send(&self, envelope: &WireEnvelope) -> Result<(), String> {
        let encoded = codec::encode(envelope).map_err(|error| {
            format!("could not encode engine message: {}", js_error_text(&error))
        })?;
        let mut shared = self.shared.borrow_mut();
        if shared.state != EngineWorkerState::Ready {
            return Err(format!(
                "cannot send engine message from state {}",
                shared.state.as_str()
            ));
        }
        let Some(worker) = shared.worker.as_ref() else {
            return Err("engine worker is missing".to_owned());
        };
        worker
            .post_message(&encoded)
            .map_err(|error| format!("could not post engine message: {}", js_error_text(&error)))?;
        shared.state = EngineWorkerState::Busy;
        Ok(())
    }

    /// Detaches handlers, terminates the Worker and permanently disposes it.
    pub fn dispose(&self) {
        let worker = {
            let mut shared = self.shared.borrow_mut();
            if shared.state == EngineWorkerState::Disposed {
                None
            } else {
                shared.state = EngineWorkerState::Disposed;
                shared.worker.take()
            }
        };
        if let Some(worker) = worker {
            worker.set_onmessage(None);
            worker.set_onerror(None);
            worker.set_onmessageerror(None);
            worker.terminate();
        }
        self.handles.borrow_mut().take();
    }

    fn mark_start_failed(&self, message: String) {
        let sink = {
            let mut shared = self.shared.borrow_mut();
            shared.state = EngineWorkerState::Failed;
            Rc::clone(&shared.sink)
        };
        sink(WorkerEvent::Failure(message));
    }
}

impl Drop for WorkerEngine {
    fn drop(&mut self) {
        self.dispose();
    }
}

fn handle_message(weak: &Weak<RefCell<Shared>>, raw: JsValue) {
    let envelope = match codec::decode::<WireEnvelope>(raw) {
        Ok(envelope) => envelope,
        Err(error) => {
            fail(
                weak,
                format!(
                    "engine worker message did not decode: {}",
                    js_error_text(&error)
                ),
            );
            return;
        }
    };

    if !envelope.has_supported_version() {
        fail(
            weak,
            "engine worker sent an unsupported transport version".to_owned(),
        );
        return;
    }

    let Some(shared_rc) = weak.upgrade() else {
        return;
    };
    let (event, failure) = {
        let mut shared = shared_rc.borrow_mut();
        match envelope.kind {
            WireKind::Ready => {
                if shared.state != EngineWorkerState::Starting {
                    (
                        None,
                        Some(format!(
                            "engine worker sent ready from state {}",
                            shared.state.as_str()
                        )),
                    )
                } else if envelope.protocol_version != Some(PROTOCOL_VERSION) {
                    (
                        None,
                        Some("engine worker reported an incompatible protocol version".to_owned()),
                    )
                } else {
                    shared.state = EngineWorkerState::Ready;
                    (
                        Some(WorkerEvent::Ready {
                            wire_version: envelope.wire_version,
                            protocol_version: envelope.protocol_version.unwrap_or_default(),
                        }),
                        None,
                    )
                }
            }
            WireKind::SearchResponse | WireKind::Error => {
                if shared.state != EngineWorkerState::Busy {
                    (
                        None,
                        Some(format!(
                            "engine worker sent a result from state {}",
                            shared.state.as_str()
                        )),
                    )
                } else {
                    shared.state = EngineWorkerState::Ready;
                    (Some(WorkerEvent::Message(envelope)), None)
                }
            }
            WireKind::SearchRequest => (
                None,
                Some("engine worker sent a request to the main thread".to_owned()),
            ),
        }
    };

    if let Some(message) = failure {
        fail(weak, message);
    } else if let Some(event) = event {
        let sink = Rc::clone(&shared_rc.borrow().sink);
        sink(event);
    }
}

fn fail(weak: &Weak<RefCell<Shared>>, message: String) {
    let Some(shared_rc) = weak.upgrade() else {
        return;
    };
    let sink = {
        let mut shared = shared_rc.borrow_mut();
        if matches!(
            shared.state,
            EngineWorkerState::Failed | EngineWorkerState::Disposed
        ) {
            return;
        }
        shared.state = EngineWorkerState::Failed;
        if let Some(worker) = shared.worker.take() {
            worker.set_onmessage(None);
            worker.set_onerror(None);
            worker.set_onmessageerror(None);
            worker.terminate();
        }
        Rc::clone(&shared.sink)
    };
    sink(WorkerEvent::Failure(message));
}

fn js_error_text(value: &JsValue) -> String {
    value.as_string().unwrap_or_else(|| format!("{value:?}"))
}
