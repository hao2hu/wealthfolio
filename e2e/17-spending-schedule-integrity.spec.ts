import { expect, type APIResponse, type Page, test } from "@playwright/test";

import { BASE_URL, createAccount, loginIfNeeded } from "./helpers";

test.describe.configure({ mode: "serial" });

const ACCOUNT_NAME = "Representative Schedule Cash";
const SCHEDULE_ID = "schedule-e2e-representative";
const LABEL_ID = "label-e2e-recurring";

async function json<T>(response: APIResponse, context: string): Promise<T> {
  expect(response.ok(), `${context}: ${response.status()} ${await response.text()}`).toBeTruthy();
  return response.json() as Promise<T>;
}

test.describe("Recurring spending schedule integrity", () => {
  let page: Page;
  let accountId: string;

  test.beforeAll(async ({ browser }) => {
    page = await browser.newPage();
    await loginIfNeeded(page);
    await createAccount(page, ACCOUNT_NAME, "CAD", "Transactions", "Cash");
    const accounts = await json<Array<{ id: string; name: string }>>(
      await page.request.get(`${BASE_URL}/api/v1/accounts`),
      "list accounts",
    );
    const account = accounts.find((item) => item.name === ACCOUNT_NAME);
    expect(account, "representative cash account").toBeDefined();
    accountId = account!.id;
    await json(
      await page.request.put(`${BASE_URL}/api/v1/spending/settings`, {
        data: { enabled: true, accountIds: [accountId] },
      }),
      "opt representative account into spending",
    );
  });

  test.afterAll(async () => {
    await page.close();
  });

  test("generated composite preserves activities, categories, labels, units, and source identity", async () => {
    test.setTimeout(120000);

    const label = await json<{ id: string }>(
      await page.request.post(`${BASE_URL}/api/v1/spending/labels`, {
        data: {
          id: LABEL_ID,
          name: "Recurring home cost",
          description: "Synthetic E2E label",
          color: "#A35742",
          startsOn: "2026-09-01",
          endsOn: "2026-12-31",
          sourceSystem: "CSV:MOZE_E2E",
          sourceRecordId: "project-home",
        },
      }),
      "create label",
    );
    expect(label.id).toBe(LABEL_ID);

    const schedule = await json<{ id: string; sourceSystem: string; sourceRecordId: string }>(
      await page.request.post(`${BASE_URL}/api/v1/spending/schedules`, {
        data: {
          id: SCHEDULE_ID,
          name: "Representative rent",
          timezone: "America/Vancouver",
          frequency: "monthly",
          interval: 1,
          startDate: "2026-09-01",
          endDate: null,
          template: {
            title: "Representative rent",
            memo: "Synthetic recurring composite",
            activities: [
              {
                accountId,
                activityType: "WITHDRAWAL",
                subtype: null,
                amount: "1250.25",
                currency: "CAD",
                notes: "Rent principal",
                role: "payment",
                categoryAssignments: [
                  { taxonomyId: "spending_categories", categoryId: "cat_housing_rent" },
                ],
              },
              {
                accountId,
                activityType: "FEE",
                subtype: null,
                amount: "5.75",
                currency: "CAD",
                notes: "Processing fee",
                role: "fee",
                categoryAssignments: [
                  { taxonomyId: "spending_categories", categoryId: "cat_fees" },
                ],
              },
            ],
            labelIds: [LABEL_ID],
          },
          predecessorId: null,
          sourceSystem: "CSV:MOZE_E2E",
          sourceRecordId: "record-recurring-definition",
          needsReview: false,
          reviewReason: null,
        },
      }),
      "create schedule",
    );
    expect(schedule).toMatchObject({
      id: SCHEDULE_ID,
      sourceSystem: "CSV:MOZE_E2E",
      sourceRecordId: "record-recurring-definition",
    });

    const materialized = await json<
      Array<{ id: string; scheduleId: string; status: string; scheduledFor: string }>
    >(
      await page.request.post(`${BASE_URL}/api/v1/spending/schedule-occurrences`, {
        data: { through: "2026-10-01" },
      }),
      "materialize occurrences",
    );
    const scheduleOccurrences = materialized.filter((item) => item.scheduleId === SCHEDULE_ID);
    expect(scheduleOccurrences).toHaveLength(2);
    const occurrence = scheduleOccurrences.find((item) => item.scheduledFor === "2026-09-01");
    const sibling = scheduleOccurrences.find((item) => item.scheduledFor === "2026-10-01");
    expect(occurrence).toMatchObject({ status: "upcoming", scheduledFor: "2026-09-01" });
    expect(sibling).toMatchObject({ status: "upcoming", scheduledFor: "2026-10-01" });

    const generated = await json<{
      id: string;
      status: string;
      spendingRecordId: string;
    }>(
      await page.request.post(
        `${BASE_URL}/api/v1/spending/schedule-occurrences/${occurrence!.id}/generate`,
      ),
      "generate occurrence",
    );
    expect(generated.status).toBe("generated");
    expect(generated.spendingRecordId).toBe(`spending-record:schedule:${occurrence!.id}`);

    const search = await json<{
      items: Array<{
        id: string;
        accountId: string;
        activityType: string;
        status: string;
        amount: string;
        currency: string;
        sourceSystem: string;
        sourceRecordId: string;
        sourceGroupId: string;
        activityDate: string;
        subtype: string | null;
        notes: string | null;
        metadata: unknown;
        assignments: Array<{ taxonomyId: string; categoryId: string; source: string }>;
        spendingRecord: { id: string; sourceSystem: string; sourceRecordId: string };
      }>;
      totalCount: number;
      transactionCount: number;
      activityCount: number;
    }>(
      await page.request.post(`${BASE_URL}/api/v1/spending/cash-activities/search`, {
        data: { accountIds: [accountId], limit: 50 },
      }),
      "search generated activities",
    );
    const rows = search.items.filter((item) => item.sourceGroupId === occurrence!.id);
    expect(rows).toHaveLength(2);
    expect(search.activityCount).toBeGreaterThanOrEqual(2);
    expect(search.transactionCount).toBeLessThan(search.activityCount);
    expect(rows.map((item) => [item.activityType, item.amount, item.currency])).toEqual(
      expect.arrayContaining([
        ["WITHDRAWAL", "1250.25", "CAD"],
        ["FEE", "5.75", "CAD"],
      ]),
    );
    for (const row of rows) {
      expect(row).toMatchObject({
        accountId,
        status: "PENDING",
        currency: "CAD",
        sourceSystem: "SCHEDULE",
        sourceGroupId: occurrence!.id,
        spendingRecord: {
          id: generated.spendingRecordId,
          sourceSystem: "SCHEDULE",
          sourceRecordId: occurrence!.id,
        },
      });
      expect(row.sourceRecordId).toMatch(new RegExp(`^${occurrence!.id}:[01]$`));
      expect(row.assignments).toHaveLength(1);
      expect(row.assignments[0]).toMatchObject({
        taxonomyId: "spending_categories",
        source: "rule",
      });
    }
    expect(rows.find((row) => row.activityType === "WITHDRAWAL")?.assignments[0].categoryId).toBe(
      "cat_housing_rent",
    );
    expect(rows.find((row) => row.activityType === "FEE")?.assignments[0].categoryId).toBe(
      "cat_fees",
    );

    const labels = await json<Record<string, Array<{ id: string }>>>(
      await page.request.post(`${BASE_URL}/api/v1/spending/activity-labels/search`, {
        data: { activityIds: rows.map((row) => row.id) },
      }),
      "list generated labels",
    );
    for (const row of rows)
      expect(labels[row.id]).toContainEqual(expect.objectContaining({ id: LABEL_ID }));

    const record = await json<{
      record: { id: string; sourceSystem: string; sourceScope: string; sourceRecordId: string };
      activities: Array<{ activityId: string; role: string; sortOrder: number }>;
    }>(
      await page.request.get(`${BASE_URL}/api/v1/spending/records/${generated.spendingRecordId}`),
      "get generated spending record",
    );
    expect(record.record).toMatchObject({
      id: generated.spendingRecordId,
      sourceSystem: "SCHEDULE",
      sourceScope: SCHEDULE_ID,
      sourceRecordId: occurrence!.id,
    });
    expect(record.activities).toEqual(
      expect.arrayContaining([
        expect.objectContaining({ role: "payment", sortOrder: 0 }),
        expect.objectContaining({ role: "fee", sortOrder: 1 }),
      ]),
    );

    const payment = rows.find((row) => row.activityType === "WITHDRAWAL")!;
    const edited = await json<{ id: string; amount: string; notes: string }>(
      await page.request.put(`${BASE_URL}/api/v1/activities`, {
        data: {
          id: payment.id,
          accountId: payment.accountId,
          asset: null,
          activityType: payment.activityType,
          subtype: payment.subtype,
          activityDate: payment.activityDate,
          currency: payment.currency,
          amount: "1300.25",
          status: payment.status,
          needsReview: false,
          notes: "One occurrence override",
          metadata:
            typeof payment.metadata === "string"
              ? payment.metadata
              : JSON.stringify(payment.metadata),
        },
      }),
      "edit only the generated occurrence activity",
    );
    expect(edited).toMatchObject({
      id: payment.id,
      amount: "1300.25",
      notes: "One occurrence override",
    });

    const schedulesAfterEdit = await json<
      Array<{
        id: string;
        template: { activities: Array<{ amount: string; notes: string | null }> };
      }>
    >(await page.request.get(`${BASE_URL}/api/v1/spending/schedules`), "list schedules after edit");
    const scheduleAfterEdit = schedulesAfterEdit.find((item) => item.id === SCHEDULE_ID)!;
    expect(scheduleAfterEdit.template.activities[0]).toMatchObject({
      amount: "1250.25",
      notes: "Rent principal",
    });

    const occurrencesAfterEdit = await json<
      Array<{
        id: string;
        status: string;
        spendingRecordId: string | null;
      }>
    >(
      await page.request.get(`${BASE_URL}/api/v1/spending/schedule-occurrences?through=2026-10-01`),
      "list occurrences after one-off edit",
    );
    expect(occurrencesAfterEdit.find((item) => item.id === sibling!.id)).toMatchObject({
      status: "upcoming",
      spendingRecordId: null,
    });

    const generatedAgain = await json<{ id: string; spendingRecordId: string }>(
      await page.request.post(
        `${BASE_URL}/api/v1/spending/schedule-occurrences/${occurrence!.id}/generate`,
      ),
      "generate occurrence idempotently",
    );
    expect(generatedAgain).toMatchObject({
      id: occurrence!.id,
      spendingRecordId: generated.spendingRecordId,
    });
    const afterRetry = await json<{ items: Array<{ sourceGroupId?: string }> }>(
      await page.request.post(`${BASE_URL}/api/v1/spending/cash-activities/search`, {
        data: { accountIds: [accountId], limit: 50 },
      }),
      "search after idempotent retry",
    );
    expect(afterRetry.items.filter((item) => item.sourceGroupId === occurrence!.id)).toHaveLength(
      2,
    );
    const editedAfterRetry = await json<{
      items: Array<{ id: string; amount: string; notes: string | null }>;
    }>(
      await page.request.post(`${BASE_URL}/api/v1/spending/cash-activities/search`, {
        data: { accountIds: [accountId], limit: 50 },
      }),
      "verify one-off edit survives idempotent generation retry",
    );
    expect(editedAfterRetry.items.find((item) => item.id === payment.id)).toMatchObject({
      amount: "1300.25",
      notes: "One occurrence override",
    });
  });
});
