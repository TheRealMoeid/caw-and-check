import { existsSync } from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { defineConfig, devices } from "@playwright/test";

const harnessDirectory = path.dirname(fileURLToPath(import.meta.url));
const repositoryRoot = path.resolve(harnessDirectory, "../..");

const channelExecutables = {
  chrome: [
    "C:\\Program Files\\Google\\Chrome\\Application\\chrome.exe",
    "C:\\Program Files (x86)\\Google\\Chrome\\Application\\chrome.exe",
    path.join(process.env.LOCALAPPDATA ?? "", "Google", "Chrome", "Application", "chrome.exe"),
  ],
  msedge: [
    "C:\\Program Files (x86)\\Microsoft\\Edge\\Application\\msedge.exe",
    "C:\\Program Files\\Microsoft\\Edge\\Application\\msedge.exe",
    path.join(process.env.LOCALAPPDATA ?? "", "Microsoft", "Edge", "Application", "msedge.exe"),
  ],
};

function channelIsInstalled(channel) {
  return channelExecutables[channel].some((candidate) => candidate && existsSync(candidate));
}

const projects = [
  {
    name: "chromium-managed",
    use: { ...devices["Desktop Chrome"], browserName: "chromium" },
  },
  {
    name: "firefox-managed",
    use: { ...devices["Desktop Firefox"], browserName: "firefox" },
  },
];

if (channelIsInstalled("msedge")) {
  projects.push({
    name: "msedge-channel",
    use: { ...devices["Desktop Chrome"], channel: "msedge" },
  });
}

if (channelIsInstalled("chrome")) {
  projects.push({
    name: "chrome-channel",
    use: { ...devices["Desktop Chrome"], channel: "chrome" },
  });
}

export default defineConfig({
  testDir: "./tests",
  fullyParallel: true,
  workers: 2,
  timeout: 30_000,
  expect: { timeout: 10_000 },
  reporter: [["list"]],
  use: {
    headless: true,
    trace: "retain-on-failure",
  },
  webServer: [
    {
      command: "node tests/browser/serve-dist.mjs dist 4173",
      cwd: repositoryRoot,
      url: "http://127.0.0.1:4173/index.html",
      reuseExistingServer: false,
      timeout: 30_000,
    },
    {
      command: "node tests/browser/serve-dist.mjs dist-test 4174",
      cwd: repositoryRoot,
      url: "http://127.0.0.1:4174/index.html",
      reuseExistingServer: false,
      timeout: 30_000,
    },
  ],
  projects,
});
