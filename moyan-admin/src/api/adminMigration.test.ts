import { afterEach, describe, expect, it, vi } from "vitest";
import {
  ImportValidationError,
  importVocabulary,
  listDecks,
  listUsers,
  updateCard,
} from "./admin";
import { setAdminToken } from "./client";

function rpcResponse(payload: unknown, status = 200) {
  return new Response(JSON.stringify(payload), {
    status,
    headers: { "Content-Type": "application/json" },
  });
}

describe("admin micro migration mapping", () => {
  afterEach(() => {
    vi.restoreAllMocks();
    sessionStorage.clear();
  });

  it("maps proto uint64 page counts and camelCase fields", async () => {
    setAdminToken("t");
    const fetchMock = vi
      .fn()
      .mockResolvedValueOnce(
        rpcResponse({
          items: [
            {
              id: "deck_1",
              ownerUserId: "system",
              sourceKey: "core",
              name: "Core",
              description: "desc",
              version: 1,
              sortOrder: 0,
              isActive: true,
              cardCount: "42",
              createdAt: "2027-01-01T00:00:00Z",
              updatedAt: "2027-01-01T00:00:00Z",
            },
          ],
          page: 1,
          pageSize: 20,
          total: "1",
        }),
      )
      .mockResolvedValueOnce(
        rpcResponse({
          items: [
            {
              id: "usr_1",
              email: "a@example.com",
              name: "A",
              provider: "google",
              status: "active",
              role: "user",
              createdAt: "2027-01-01T00:00:00Z",
            },
          ],
          page: 1,
          pageSize: 20,
          total: "1",
        }),
      );
    vi.stubGlobal("fetch", fetchMock);

    const decks = await listDecks({ page: 1, page_size: 20 });
    const users = await listUsers({ page: 1, page_size: 20 });

    expect(decks.total).toBe(1);
    expect(decks.items[0].card_count).toBe(42);
    expect(decks.items[0].source_key).toBe("core");
    expect(users.items[0].created_at).toBe("2027-01-01T00:00:00Z");
    expect(new Headers(fetchMock.mock.calls[0][1].headers).get("Micro-Method")).toBe(
      "VocabularyService.ListDecks",
    );
    expect(new Headers(fetchMock.mock.calls[1][1].headers).get("Micro-Method")).toBe(
      "UserService.ListUsers",
    );
  });

  it("wraps optional repeated card fields with presence-aware messages", async () => {
    setAdminToken("t");
    const fetchMock = vi.fn().mockResolvedValue(
      rpcResponse({
        card: {
          id: "card_1",
          deckId: "deck_1",
          front: "hello",
          back: "你好",
          pronunciation: "/həˈloʊ/",
          tags: ["basic"],
          examples: [
            {
              id: "ex_1",
              sentenceEn: "Hello!",
              translationZh: "你好！",
            },
          ],
          createdAt: "2027-01-01T00:00:00Z",
          updatedAt: "2027-01-02T00:00:00Z",
        },
      }),
    );
    vi.stubGlobal("fetch", fetchMock);

    const card = await updateCard("card_1", {
      tags: ["basic"],
      examples: [
        { id: "ex_1", sentence_en: "Hello!", translation_zh: "你好！" },
      ],
    });

    const body = JSON.parse(fetchMock.mock.calls[0][1].body as string);
    expect(body).toEqual({
      cardId: "card_1",
      tags: { items: ["basic"] },
      examples: {
        items: [
          { id: "ex_1", sentenceEn: "Hello!", translationZh: "你好！" },
        ],
      },
    });
    expect(card.examples[0].sentence_en).toBe("Hello!");
    expect(card.deck_id).toBe("deck_1");
  });

  it("turns 42200 import errors into ImportValidationError with backend message", async () => {
    setAdminToken("t");
    vi.stubGlobal(
      "fetch",
      vi.fn().mockResolvedValue(
        rpcResponse({
          result: {
            errCode: 42200,
            message: "导入校验失败",
          },
          errors: [
            {
              sheet: "Cards",
              row: 3,
              field: "front",
              message: "front is required",
            },
          ],
        }),
      ),
    );

    const file = new File([new Uint8Array([1, 2, 3])], "cards.xlsx");
    await expect(importVocabulary(file, "merge")).rejects.toMatchObject({
      name: "ImportValidationError",
      message: "导入校验失败",
      errCode: 42200,
      errors: [
        {
          sheet: "Cards",
          row: 3,
          field: "front",
          message: "front is required",
        },
      ],
    } satisfies Partial<ImportValidationError>);
  });
});
