import { expect, test } from "@playwright/test";

const productionUrl = "http://127.0.0.1:4173";
const probeUrl = "http://127.0.0.1:4174";

const workerAssets = [
  "/engine_worker_loader.js",
  "/engine_worker.js",
  "/engine_worker_bg.wasm",
];

test("production page does not fetch or start the engine worker", async ({ page }) => {
  const workerRequests = [];
  page.on("request", (request) => {
    if (/engine_worker/.test(request.url())) {
      workerRequests.push(request.url());
    }
  });

  await page.goto(`${productionUrl}/`);
  await page.waitForLoadState("networkidle");

  expect(workerRequests).toEqual([]);
  expect(page.workers()).toHaveLength(0);
});

test("root deployment serves worker assets with the required MIME types and no isolation headers", async ({
  page,
  request,
}) => {
  await page.goto(`${productionUrl}/`);
  expect(await page.evaluate(() => window.crossOriginIsolated)).toBe(false);

  const pageResponse = await request.get(`${productionUrl}/`);
  expect(pageResponse.ok()).toBe(true);
  expect(pageResponse.headers()["content-type"]).toContain("text/html");

  const expectedTypes = new Map([
    ["/engine_worker_loader.js", "text/javascript"],
    ["/engine_worker.js", "text/javascript"],
    ["/engine_worker_bg.wasm", "application/wasm"],
  ]);

  for (const [asset, expectedType] of expectedTypes) {
    const response = await request.get(`${productionUrl}${asset}`);
    expect(response.ok(), asset).toBe(true);
    expect(response.headers()["content-type"], asset).toContain(expectedType);
    for (const header of [
      "cross-origin-opener-policy",
      "cross-origin-embedder-policy",
    ]) {
      expect(response.headers()[header], `${asset} ${header}`).toBeUndefined();
    }
  }

  const loader = await (await request.get(`${productionUrl}/engine_worker_loader.js`)).text();
  expect(loader).toContain("from './engine_worker.js'");
  expect(loader).toContain("await init()");

  const exactAssets = await page.evaluate(async () => {
    const names = [
      "/engine_worker_loader.js",
      "/engine_worker.js",
      "/engine_worker_bg.wasm",
    ];
    return Promise.all(
      names.map(async (name) => {
        const response = await fetch(name);
        return {
          name,
          status: response.status,
          type: response.headers.get("content-type"),
        };
      }),
    );
  });
  expect(exactAssets.map((asset) => asset.status)).toEqual([200, 200, 200]);
  expect(exactAssets.map((asset) => asset.name)).toEqual(workerAssets);
});

test("the separate worker is loaded lazily on demand as a module and sends typed Ready", async ({
  page,
}) => {
  const workerRequests = [];
  page.on("request", (request) => {
    if (/engine_worker/.test(request.url())) {
      workerRequests.push(new URL(request.url()).pathname);
    }
  });

  await page.goto(`${probeUrl}/`);
  await page.waitForFunction(() => {
    try {
      return window.wasmBindings?.engineWorkerProbeState?.() === "absent";
    } catch {
      return false;
    }
  });
  await page.waitForLoadState("networkidle");

  expect(workerRequests).toEqual([]);
  expect(page.workers()).toHaveLength(0);

  const readyEvent = await page.evaluate(
    () =>
      new Promise((resolve, reject) => {
        const timer = setTimeout(
          () => reject(new Error("timed out waiting for typed Ready")),
          10_000,
        );
        window.wasmBindings.engineWorkerProbeStart((event) => {
          if (event === "ready:1:1") {
            clearTimeout(timer);
            resolve(event);
          } else if (event.startsWith("failure:")) {
            clearTimeout(timer);
            reject(new Error(event));
          }
        });
      }),
  );

  expect(readyEvent).toBe("ready:1:1");
  await expect.poll(() => page.workers().length).toBe(1);
  expect(workerRequests).toEqual(
    expect.arrayContaining([
      "/engine_worker_loader.js",
      "/engine_worker.js",
      "/engine_worker_bg.wasm",
    ]),
  );

  const worker = page.workers()[0];
  const workerUrl = await worker.evaluate(() => self.location.href);
  expect(new URL(workerUrl, page.url()).pathname).toBe("/engine_worker_loader.js");
  expect(
    await worker.evaluate(
      () => typeof DedicatedWorkerGlobalScope !== "undefined" && self instanceof DedicatedWorkerGlobalScope,
    ),
  ).toBe(true);
  expect(
    await page.evaluate(() => window.wasmBindings.engineWorkerProbeState()),
  ).toBe("ready");

  await page.evaluate(() => window.wasmBindings.engineWorkerProbeDispose());
  await expect.poll(() => page.workers().length).toBe(0);
  expect(
    await page.evaluate(() => window.wasmBindings.engineWorkerProbeState()),
  ).toBe("absent");
});
