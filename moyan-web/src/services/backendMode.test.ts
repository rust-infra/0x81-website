import { afterEach, describe, expect, it, vi } from "vitest";

async function loadModule(env: Record<string, string | undefined>) {
  vi.resetModules();
  const meta = import.meta.env as Record<string, string | undefined>;
  for (const [key, value] of Object.entries(env)) {
    if (value === undefined) delete meta[key];
    else meta[key] = value;
  }
  return import("./backendMode");
}

afterEach(() => {
  const meta = import.meta.env as Record<string, string | undefined>;
  delete meta.VITE_MICRO_URL;
  delete meta.VITE_AUTH_URL;
  delete meta.VITE_SERVER_MODE;
});

describe("hasBackend", () => {
  it("VITE_SERVER_MODE=1 enables server mode with same-origin prefixes", async () => {
    const { MICRO_BASE, AUTH_BASE, hasBackend } = await loadModule({
      VITE_SERVER_MODE: "1",
      VITE_MICRO_URL: undefined,
      VITE_AUTH_URL: undefined,
    });
    expect(hasBackend()).toBe(true);
    expect(MICRO_BASE).toBe("");
    expect(AUTH_BASE).toBe("");
  });

  it("VITE_SERVER_MODE=0 disables server mode even with a micro URL", async () => {
    const { hasBackend } = await loadModule({
      VITE_SERVER_MODE: "0",
      VITE_MICRO_URL: "http://127.0.0.1:8080",
    });
    expect(hasBackend()).toBe(false);
  });

  it("VITE_MICRO_URL enables server mode and points requests to the gateway", async () => {
    const { MICRO_BASE, AUTH_BASE, hasBackend } = await loadModule({
      VITE_SERVER_MODE: undefined,
      VITE_MICRO_URL: "http://127.0.0.1:8080",
      VITE_AUTH_URL: "http://127.0.0.1:4329",
    });
    expect(hasBackend()).toBe(true);
    expect(MICRO_BASE).toBe("http://127.0.0.1:8080");
    expect(AUTH_BASE).toBe("http://127.0.0.1:4329");
  });

  it("no URL and no flag stays in local mode outside production", async () => {
    expect(import.meta.env.PROD).toBe(false);
    const { MICRO_BASE, AUTH_BASE, hasBackend } = await loadModule({
      VITE_SERVER_MODE: undefined,
      VITE_MICRO_URL: undefined,
      VITE_AUTH_URL: undefined,
    });
    expect(hasBackend()).toBe(false);
    expect(MICRO_BASE).toBe("");
    expect(AUTH_BASE).toBe("");
  });
});
