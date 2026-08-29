import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { toast } from "sonner";

import { QueryKeys } from "@/lib/query-keys";

import {
  createSpendingSchedule,
  generateScheduleOccurrence,
  listScheduleOccurrences,
  listSpendingSchedules,
  materializeScheduleOccurrences,
  setSpendingScheduleStatus,
  skipScheduleOccurrence,
} from "../adapters/schedules";
import type { NewSpendingSchedule, SpendingScheduleStatus } from "../types/schedule";

const key = [QueryKeys.SPENDING_SCHEDULES] as const;

export function useSpendingSchedules() {
  return useQuery({ queryKey: key, queryFn: listSpendingSchedules, staleTime: 30_000 });
}

export function useScheduleOccurrences(through?: string) {
  return useQuery({
    queryKey: [...key, "occurrences", through],
    queryFn: async () => {
      if (through) await materializeScheduleOccurrences(through);
      return listScheduleOccurrences(undefined, through);
    },
    staleTime: 30_000,
  });
}

export function useSpendingScheduleMutations() {
  const queryClient = useQueryClient();
  const invalidate = () => queryClient.invalidateQueries({ queryKey: key });

  const create = useMutation({
    mutationFn: (schedule: NewSpendingSchedule) => createSpendingSchedule(schedule),
    onSuccess: () => {
      invalidate();
      toast.success("Recurring schedule created.");
    },
    onError: () => toast.error("Failed to create recurring schedule."),
  });
  const materialize = useMutation({
    mutationFn: (through: string) => materializeScheduleOccurrences(through),
    onSuccess: invalidate,
    onError: () => toast.error("Failed to refresh upcoming occurrences."),
  });
  const generate = useMutation({
    mutationFn: (id: string) => generateScheduleOccurrence(id),
    onSuccess: invalidate,
    onError: () => toast.error("Failed to generate the pending transaction."),
  });
  const skip = useMutation({
    mutationFn: (id: string) => skipScheduleOccurrence(id),
    onSuccess: invalidate,
    onError: () => toast.error("Failed to skip the occurrence."),
  });
  const setStatus = useMutation({
    mutationFn: ({ id, status }: { id: string; status: SpendingScheduleStatus }) =>
      setSpendingScheduleStatus(id, status),
    onSuccess: invalidate,
    onError: () => toast.error("Failed to update the schedule."),
  });

  return { create, materialize, generate, skip, setStatus };
}
