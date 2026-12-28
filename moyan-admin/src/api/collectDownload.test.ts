import { describe, expect, it } from "vitest";
import { filenameFromContentDisposition } from "./admin";

describe("filenameFromContentDisposition", () => {
  it("prefers the RFC 5987 UTF-8 filename", () => {
    const header =
      "attachment; filename=\"___-__.txt\"; filename*=UTF-8''%E7%AC%AC%E4%B8%80%E8%AF%BE.txt";
    expect(filenameFromContentDisposition(header)).toBe("第一课.txt");
  });

  it("falls back to a quoted ASCII filename", () => {
    expect(
      filenameFromContentDisposition('attachment; filename="Unit_3_Daily.mp3"'),
    ).toBe("Unit_3_Daily.mp3");
  });

  it("accepts an unquoted filename", () => {
    expect(
      filenameFromContentDisposition("attachment; filename=video.m4a"),
    ).toBe("video.m4a");
  });

  it("returns null when the header is absent or has no filename", () => {
    expect(filenameFromContentDisposition(null)).toBeNull();
    expect(filenameFromContentDisposition("attachment")).toBeNull();
  });
});
