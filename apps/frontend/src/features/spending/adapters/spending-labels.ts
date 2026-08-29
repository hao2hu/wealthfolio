import { invoke } from "#platform";

import type {
  LabelSpendingSummary,
  LabelSummariesRequest,
  NewSpendingLabel,
  SpendingActivityLabel,
  SpendingLabel,
  SpendingLabelAssignmentSource,
  SpendingLabelReviewState,
} from "../types/label";

export async function getLabelSpendingSummaries(
  request: LabelSummariesRequest,
): Promise<LabelSpendingSummary[]> {
  return invoke<LabelSpendingSummary[]>("get_label_spending_summaries", { request });
}

export function listSpendingLabels(includeArchived = false): Promise<SpendingLabel[]> {
  return invoke("list_spending_labels", { includeArchived });
}

export function createSpendingLabel(label: NewSpendingLabel): Promise<SpendingLabel> {
  return invoke("create_spending_label", { label });
}

export function getSpendingLabelsForActivities(
  activityIds: string[],
): Promise<Record<string, SpendingLabel[]>> {
  return invoke("get_spending_labels_for_activities", { activityIds });
}

export function assignSpendingLabel(
  activityId: string,
  labelId: string,
  source: SpendingLabelAssignmentSource = "manual",
  confidence: number | null = null,
  reviewState: SpendingLabelReviewState = "confirmed",
): Promise<SpendingActivityLabel> {
  return invoke("assign_spending_label", {
    activityId,
    labelId,
    source,
    confidence,
    reviewState,
  });
}

export function unassignSpendingLabel(activityId: string, labelId: string): Promise<void> {
  return invoke("unassign_spending_label", { activityId, labelId });
}
