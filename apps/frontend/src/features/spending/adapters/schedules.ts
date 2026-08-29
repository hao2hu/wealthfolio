import { invoke } from "#platform";

import type {
  NewSpendingSchedule,
  SpendingSchedule,
  SpendingScheduleOccurrence,
  SpendingScheduleStatus,
} from "../types/schedule";

export function listSpendingSchedules(): Promise<SpendingSchedule[]> {
  return invoke("list_spending_schedules");
}

export function createSpendingSchedule(schedule: NewSpendingSchedule): Promise<SpendingSchedule> {
  return invoke("create_spending_schedule", { schedule });
}

export function listScheduleOccurrences(
  scheduleId?: string,
  through?: string,
): Promise<SpendingScheduleOccurrence[]> {
  return invoke("list_schedule_occurrences", { scheduleId, through });
}

export function materializeScheduleOccurrences(
  through: string,
): Promise<SpendingScheduleOccurrence[]> {
  return invoke("materialize_schedule_occurrences", { through });
}

export function generateScheduleOccurrence(id: string): Promise<SpendingScheduleOccurrence> {
  return invoke("generate_schedule_occurrence", { id });
}

export function skipScheduleOccurrence(id: string): Promise<SpendingScheduleOccurrence> {
  return invoke("skip_schedule_occurrence", { id });
}

export function setSpendingScheduleStatus(
  id: string,
  status: SpendingScheduleStatus,
): Promise<SpendingSchedule> {
  return invoke("set_spending_schedule_status", { id, status });
}

export function linkScheduleOccurrence(
  id: string,
  recordId: string,
  overridden = false,
): Promise<SpendingScheduleOccurrence> {
  return invoke("link_schedule_occurrence", { id, recordId, overridden });
}

export function replaceSpendingScheduleFrom(
  id: string,
  effectiveDate: string,
  successor: NewSpendingSchedule,
): Promise<SpendingSchedule> {
  return invoke("replace_spending_schedule_from", { id, effectiveDate, successor });
}
