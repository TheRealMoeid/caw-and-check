import { expect, test } from "@playwright/test";

const productionUrl = "http://127.0.0.1:4173";
const probeUrl = "http://127.0.0.1:4174";
const probeMarker = "caw-and-check-transport-probe-v1";

test("every u64 boundary survives Rust -> JS -> Worker -> Rust -> JS -> Rust with BigInt", async ({
  page,
}) => {
  await page.goto(`${probeUrl}/`);
  await page.waitForFunction(() => {
    try {
      return window.wasmBindings?.transportProbeCaseCount?.() === 6;
    } catch {
      return false;
    }
  });

  const report = await page.evaluate(async () => {
    const values = [
      0n,
      1n,
      9_007_199_254_740_991n,
      9_007_199_254_740_992n,
      0x8000_0000_0000_0000n,
      18_446_744_073_709_551_615n,
    ];
    const marker = "caw-and-check-transport-probe-v1";
    const bindings = window.wasmBindings;

    function assert(condition, message) {
      if (!condition) {
        throw new Error(message);
      }
    }

    assert(bindings.transportProbeCaseCount() === 6, "expected six probe cases");

    function inspectRequest(request, expected, label) {
      assert(request !== null && typeof request === "object", `${label} request missing`);
      assert(typeof request.request_id === "bigint", `${label} request_id is not bigint`);
      assert(typeof request.generation === "bigint", `${label} generation is not bigint`);
      assert(typeof request.game_id === "bigint", `${label} game_id is not bigint`);
      assert(request.request_id === expected, `${label} request_id value changed`);
      assert(request.generation === expected, `${label} generation value changed`);
      assert(request.game_id === expected, `${label} game_id value changed`);
      assert(request.ply === 4, `${label} ply changed`);
      assert(request.protocol_version === 1, `${label} protocol version changed`);
      assert(request.profile_id === "preview-baseline", `${label} profile changed`);
      assert(request.history_keys.length === 5, `${label} history key count changed`);
      for (const [index, key] of request.history_keys.entries()) {
        assert(typeof key === "bigint", `${label} history_keys[${index}] is not bigint`);
        assert(key === expected, `${label} history_keys[${index}] value changed`);
      }
      assert(typeof request.limits.max_nodes === "bigint", `${label} max_nodes is not bigint`);
      assert(
        typeof request.limits.soft_time_ms === "bigint",
        `${label} soft_time_ms is not bigint`,
      );
      assert(
        typeof request.limits.hard_time_ms === "bigint",
        `${label} hard_time_ms is not bigint`,
      );
      assert(request.limits.max_nodes === expected, `${label} max_nodes value changed`);
      assert(request.limits.soft_time_ms === expected, `${label} soft_time_ms value changed`);
      assert(
        request.limits.hard_time_ms === expected,
        `${label} hard_time_ms value changed`,
      );
      assert(typeof request.seed === "bigint", `${label} seed is not bigint`);
      assert(request.seed === expected, `${label} seed value changed`);
    }

    function inspectResponse(response, expected, label) {
      assert(response !== null && typeof response === "object", `${label} response missing`);
      assert(typeof response.request_id === "bigint", `${label} response request_id is not bigint`);
      assert(typeof response.generation === "bigint", `${label} response generation is not bigint`);
      assert(typeof response.game_id === "bigint", `${label} response game_id is not bigint`);
      assert(response.request_id === expected, `${label} response request_id value changed`);
      assert(response.generation === expected, `${label} response generation value changed`);
      assert(response.game_id === expected, `${label} response game_id value changed`);
      assert(response.outcome === "search", `${label} outcome changed`);
      assert(response.result, `${label} result missing`);
      const diagnostics = response.result.diagnostics;
      assert(diagnostics, `${label} diagnostics missing`);
      for (const field of ["nodes", "elapsed_ms", "table_hits", "table_stores"]) {
        assert(
          typeof diagnostics[field] === "bigint",
          `${label} diagnostics.${field} is not bigint`,
        );
        assert(
          diagnostics[field] === expected,
          `${label} diagnostics.${field} value changed`,
        );
      }
    }

    const worker = new Worker("/engine_worker_loader.js", { type: "module" });
    const inbox = [];
    const waiters = [];
    let workerError = null;
    worker.onmessage = (event) => {
      inbox.push(event.data);
      const waiter = waiters.shift();
      if (waiter) {
        waiter.resolve(inbox.shift());
      }
    };
    worker.onerror = (event) => {
      workerError = new Error(event.message || "worker error event");
      for (const waiter of waiters.splice(0)) {
        waiter.reject(workerError);
      }
    };
    worker.onmessageerror = () => {
      workerError = new Error("worker messageerror event");
      for (const waiter of waiters.splice(0)) {
        waiter.reject(workerError);
      }
    };

    function nextMessage(label) {
      if (inbox.length > 0) {
        return Promise.resolve(inbox.shift());
      }
      if (workerError) {
        return Promise.reject(workerError);
      }
      return new Promise((resolve, reject) => {
        const timer = setTimeout(
          () => reject(new Error(`timed out waiting for ${label}`)),
          15_000,
        );
        waiters.push({
          resolve(value) {
            clearTimeout(timer);
            resolve(value);
          },
          reject(error) {
            clearTimeout(timer);
            reject(error);
          },
        });
      });
    }

    try {
      const ready = await nextMessage("worker Ready");
      assert(ready.kind === "ready", "ready kind mismatch");
      assert(ready.wire_version === 1, "ready wire version mismatch");
      assert(ready.protocol_version === 1, "ready protocol version mismatch");

      const completedValues = [];
      for (let index = 0; index < values.length; index += 1) {
        const expected = values[index];
        const outbound = bindings.transportProbeEncodeRequest(index);
        assert(outbound.kind === "search_request", `case ${index} outbound kind mismatch`);
        assert(outbound.wire_version === 1, `case ${index} outbound wire version mismatch`);
        inspectRequest(outbound.request, expected, `case ${index} outbound`);

        worker.postMessage(outbound);
        const inbound = await nextMessage(`case ${index} response`);
        assert(inbound.kind === "search_response", `case ${index} inbound kind mismatch`);
        assert(inbound.wire_version === 1, `case ${index} inbound wire version mismatch`);
        assert(inbound.probe_marker === marker, `case ${index} probe marker missing`);
        inspectRequest(inbound.request, expected, `case ${index} echoed`);
        inspectResponse(inbound.response, expected, `case ${index} inbound`);

        bindings.transportProbeDecodeResponse(index, inbound);
        completedValues.push(expected.toString());
      }

      return { ready, completedValues };
    } finally {
      worker.terminate();
    }
  });

  expect(report.ready).toMatchObject({ kind: "ready", wire_version: 1, protocol_version: 1 });
  expect(report.completedValues).toEqual([
    "0",
    "1",
    "9007199254740991",
    "9007199254740992",
    "9223372036854775808",
    "18446744073709551615",
  ]);
});

test("probe code is excluded from production app and worker bundles", async ({ page, request }) => {
  await page.goto(`${productionUrl}/`);
  const productionExports = await page.evaluate(() => {
    const bindings = window.wasmBindings;
    return {
      hasBindings: typeof bindings !== "undefined",
      hasProbeEncode:
        !!bindings && typeof bindings.transportProbeEncodeRequest === "function",
      hasWorkerProbe:
        !!bindings && typeof bindings.engineWorkerProbeStart === "function",
    };
  });
  expect(productionExports.hasProbeEncode).toBe(false);
  expect(productionExports.hasWorkerProbe).toBe(false);

  const marker = Buffer.from(probeMarker, "utf8");
  const productionWasm = await (await request.get(`${productionUrl}/engine_worker_bg.wasm`)).body();
  const testWasm = await (await request.get(`${probeUrl}/engine_worker_bg.wasm`)).body();
  expect(productionWasm.includes(marker)).toBe(false);
  expect(testWasm.includes(marker)).toBe(true);
});

test("production worker has no synthetic probe or search handler", async ({ page }) => {
  await page.goto(`${productionUrl}/`);

  const response = await page.evaluate(async () => {
    const worker = new Worker("/engine_worker_loader.js", { type: "module" });
    const messages = [];
    let resolveMessage;
    worker.onmessage = (event) => {
      messages.push(event.data);
      if (resolveMessage) {
        resolveMessage(messages.shift());
        resolveMessage = undefined;
      }
    };
    worker.onerror = (event) => {
      throw new Error(event.message || "worker error");
    };

    const next = () =>
      messages.length > 0
        ? Promise.resolve(messages.shift())
        : new Promise((resolve) => {
            resolveMessage = resolve;
          });

    try {
      const ready = await next();
      if (ready.kind !== "ready") {
        throw new Error("worker did not send ready");
      }
      worker.postMessage({
        wire_version: 1,
        kind: "search_request",
        request: {
          protocol_version: 1,
          request_id: 0n,
          generation: 0n,
          game_id: 1n,
          ply: 0,
          position_fen: "8/8/8/8/8/8/8/K6k w - - 0 1",
          history_keys: [0n],
          profile_id: "preview-baseline",
          limits: {},
        },
      });
      return await next();
    } finally {
      worker.terminate();
    }
  });

  expect(response.kind).toBe("error");
  expect(response.error.code).toBe("unsupported_message");
  expect(response.error.message).toContain("search is not implemented");
});
