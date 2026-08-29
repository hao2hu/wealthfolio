import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";

import { QueryKeys } from "@/lib/query-keys";

import {
  assignSpendingLabel,
  createSpendingLabel,
  getSpendingLabelsForActivities,
  listSpendingLabels,
  unassignSpendingLabel,
} from "../adapters/spending-labels";
import { invalidateSpendingCaches } from "../lib/invalidation";
import type { NewSpendingLabel } from "../types/label";

const STALE_TIME = 60_000;

export function useSpendingLabels() {
  return useQuery({
    queryKey: [QueryKeys.SPENDING_LABELS],
    queryFn: () => listSpendingLabels(false),
    staleTime: STALE_TIME,
  });
}

export function useActivitySpendingLabels(activityIds: string[]) {
  const stableIds = [...activityIds].sort();
  return useQuery({
    queryKey: [QueryKeys.SPENDING_LABELS, "activities", stableIds],
    queryFn: () => getSpendingLabelsForActivities(stableIds),
    enabled: stableIds.length > 0,
    staleTime: STALE_TIME,
  });
}

export function useSpendingLabelMutations() {
  const queryClient = useQueryClient();
  const invalidate = () => {
    queryClient.invalidateQueries({ queryKey: [QueryKeys.SPENDING_LABELS] });
    invalidateSpendingCaches(queryClient);
  };

  const create = useMutation({
    mutationFn: (label: NewSpendingLabel) => createSpendingLabel(label),
    onSuccess: invalidate,
  });
  const assign = useMutation({
    mutationFn: ({ activityId, labelId }: { activityId: string; labelId: string }) =>
      assignSpendingLabel(activityId, labelId),
    onSuccess: invalidate,
  });
  const unassign = useMutation({
    mutationFn: ({ activityId, labelId }: { activityId: string; labelId: string }) =>
      unassignSpendingLabel(activityId, labelId),
    onSuccess: invalidate,
  });

  return { create, assign, unassign };
}
