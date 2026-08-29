import { afterEach, describe, expect, it, vi } from "vitest";

import surfaceContract from "../../../../../crates/spending/tests/fixtures/representative-spending-surface-v1.json";
import { invoke } from "./core";

const representativeRecord = {
  id: "record-representative-composite",
  title: "Representative mixed-unit payment",
  originalDescription: "Synthetic source description",
  memo: "Transport contract fixture",
  occurredAt: "2026-08-29T19:30:00Z",
  sourceSystem: "CSV:REPRESENTATIVE",
  sourceScope: "account-cash",
  sourceRecordId: "source-composite-1",
  importRunId: "import-run-representative",
  reviewState: "needs_review",
  merchantId: null,
  activities: [
    { activityId: "activity-payment", role: "payment", sortOrder: 0 },
    { activityId: "activity-reward", role: "reward", sortOrder: 1 },
  ],
};

afterEach(() => {
  vi.unstubAllGlobals();
});

describe("web spending transport contract", () => {
  it("sends the same representative record body used by the desktop contract", async () => {
    const fetchMock = vi.fn().mockResolvedValue(
      new Response(JSON.stringify({ record: representativeRecord, activities: [] }), {
        status: 200,
        headers: { "Content-Type": "application/json" },
      }),
    );
    vi.stubGlobal("fetch", fetchMock);

    await invoke("create_spending_record", { record: representativeRecord });

    expect(fetchMock).toHaveBeenCalledOnce();
    const [url, init] = fetchMock.mock.calls[0] as [string, RequestInit];
    expect(url).toBe("/api/v1/spending/records");
    expect(init.method).toBe("POST");
    expect(init.headers).toEqual({ "Content-Type": "application/json" });
    expect(typeof init.body).toBe("string");
    expect(JSON.parse(init.body as string)).toEqual(representativeRecord);
  });

  it("passes the versioned semantic request without changing filters or units", async () => {
    const fetchMock = vi
      .fn()
      .mockResolvedValue(
        new Response(JSON.stringify({ semanticVersion: "spending_facts_v1" }), { status: 200 }),
      );
    vi.stubGlobal("fetch", fetchMock);
    const request = surfaceContract.semanticRequest;

    await invoke("query_semantic_spending", { request });

    const [url, init] = fetchMock.mock.calls[0] as [string, RequestInit];
    expect(url).toBe("/api/v1/spending/semantic-query");
    expect(init.method).toBe("POST");
    expect(typeof init.body).toBe("string");
    expect(JSON.parse(init.body as string)).toEqual(request);
  });

  it.each([
    ["create_unit", { unit: surfaceContract.unit }, "/api/v1/spending/units", surfaceContract.unit],
    [
      "create_unit_valuation",
      { valuation: surfaceContract.valuation },
      "/api/v1/spending/unit-valuations",
      surfaceContract.valuation,
    ],
    [
      "create_spending_label",
      { label: surfaceContract.label },
      "/api/v1/spending/labels",
      surfaceContract.label,
    ],
    [
      "create_spending_schedule",
      { schedule: surfaceContract.schedule },
      "/api/v1/spending/schedules",
      surfaceContract.schedule,
    ],
  ])("preserves the representative %s payload", async (command, payload, path, expectedBody) => {
    const fetchMock = vi.fn().mockResolvedValue(new Response("{}", { status: 200 }));
    vi.stubGlobal("fetch", fetchMock);

    await invoke(command, payload);

    const [url, init] = fetchMock.mock.calls[0] as [string, RequestInit];
    expect(url).toBe(path);
    expect(init.method).toBe("POST");
    expect(typeof init.body).toBe("string");
    expect(JSON.parse(init.body as string)).toEqual(expectedBody);
  });

  it.each([
    [
      "get_spending_record",
      { id: "record/1" },
      "GET",
      "/api/v1/spending/records/record%2F1",
      undefined,
    ],
    ["list_spending_merchants", undefined, "GET", "/api/v1/spending/merchants", undefined],
    [
      "generate_schedule_occurrence",
      { id: "occurrence/1" },
      "POST",
      "/api/v1/spending/schedule-occurrences/occurrence%2F1/generate",
      undefined,
    ],
    [
      "skip_schedule_occurrence",
      { id: "occurrence-1" },
      "POST",
      "/api/v1/spending/schedule-occurrences/occurrence-1/skip",
      undefined,
    ],
    [
      "set_spending_schedule_status",
      { id: "schedule-1", status: "paused" },
      "PUT",
      "/api/v1/spending/schedules/schedule-1/status",
      { status: "paused" },
    ],
    [
      "link_schedule_occurrence",
      { id: "occurrence-1", recordId: "record-1", overridden: true },
      "POST",
      "/api/v1/spending/schedule-occurrences/occurrence-1/link",
      { recordId: "record-1", overridden: true },
    ],
    [
      "assign_spending_label",
      {
        activityId: "activity-1",
        labelId: "label-trip",
        source: "import",
        confidence: null,
        reviewState: "confirmed",
      },
      "POST",
      "/api/v1/spending/activities/activity-1/labels",
      {
        labelId: "label-trip",
        source: "import",
        confidence: null,
        reviewState: "confirmed",
      },
    ],
    [
      "unassign_spending_label",
      { activityId: "activity/1", labelId: "label/trip" },
      "DELETE",
      "/api/v1/spending/activities/activity%2F1/labels/label%2Ftrip",
      undefined,
    ],
    [
      "set_spending_record_merchant",
      { recordId: "record-1", merchantId: "merchant-1" },
      "PUT",
      "/api/v1/spending/records/record-1/merchant",
      { merchantId: "merchant-1" },
    ],
    [
      "list_spending_record_links",
      { recordId: "record-1" },
      "GET",
      "/api/v1/spending/records/record-1/links",
      undefined,
    ],
    [
      "delete_spending_record_link",
      { id: "link-1" },
      "DELETE",
      "/api/v1/spending/record-links/link-1",
      undefined,
    ],
  ])("maps %s to its web route", async (command, payload, method, path, expectedBody) => {
    const fetchMock = vi.fn().mockResolvedValue(new Response("{}", { status: 200 }));
    vi.stubGlobal("fetch", fetchMock);

    await invoke(command, payload);

    const [url, init] = fetchMock.mock.calls[0] as [string, RequestInit];
    expect(url).toBe(path);
    expect(init.method).toBe(method);
    if (expectedBody === undefined) {
      expect(init.body).toBeUndefined();
    } else {
      expect(typeof init.body).toBe("string");
      expect(JSON.parse(init.body as string)).toEqual(expectedBody);
    }
  });

  it("reads the complete valuation registry used by generic export", async () => {
    const valuations = [
      {
        id: "valuation-point-cad",
        fromUnitCode: "POINT",
        toUnitCode: "CAD",
        rate: "0.01234567",
        effectiveAt: "2026-08-01T00:00:00Z",
        source: "import",
      },
    ];
    const fetchMock = vi
      .fn()
      .mockResolvedValue(new Response(JSON.stringify(valuations), { status: 200 }));
    vi.stubGlobal("fetch", fetchMock);

    await expect(invoke("list_unit_valuations")).resolves.toEqual(valuations);

    const [url, init] = fetchMock.mock.calls[0] as [string, RequestInit];
    expect(url).toBe("/api/v1/spending/unit-valuations");
    expect(init.method).toBe("GET");
    expect(init.body).toBeUndefined();
  });
});
