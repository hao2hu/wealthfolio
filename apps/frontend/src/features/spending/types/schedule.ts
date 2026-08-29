export type ScheduleFrequency = "daily" | "weekly" | "monthly" | "yearly";
export type SpendingScheduleStatus = "active" | "paused" | "ended";
export type ScheduleOccurrenceStatus = "upcoming" | "generated" | "skipped" | "overridden";

export interface ScheduleCategoryAssignment {
  taxonomyId: string;
  categoryId: string;
}

export interface ScheduleActivityTemplate {
  accountId: string;
  activityType: string;
  subtype?: string | null;
  amount: string;
  currency: string;
  notes?: string | null;
  role:
    | "payment"
    | "receipt"
    | "fee"
    | "tax"
    | "discount"
    | "reward"
    | "receivable"
    | "payable"
    | "transfer_out"
    | "transfer_in";
  categoryAssignments: ScheduleCategoryAssignment[];
}

export interface SpendingScheduleTemplate {
  title?: string | null;
  memo?: string | null;
  activities: ScheduleActivityTemplate[];
  labelIds: string[];
}

export interface NewSpendingSchedule {
  id?: string | null;
  name: string;
  timezone: string;
  frequency: ScheduleFrequency;
  interval: number;
  startDate: string;
  endDate?: string | null;
  template: SpendingScheduleTemplate;
  predecessorId?: string | null;
  sourceSystem?: string | null;
  sourceRecordId?: string | null;
  needsReview?: boolean;
  reviewReason?: string | null;
}

export interface SpendingSchedule extends Omit<NewSpendingSchedule, "id"> {
  id: string;
  nextOccurrence: string;
  status: SpendingScheduleStatus;
  templateVersion: number;
  needsReview: boolean;
  createdAt: string;
  updatedAt: string;
}

export interface SpendingScheduleOccurrence {
  id: string;
  scheduleId: string;
  scheduledFor: string;
  spendingRecordId?: string | null;
  status: ScheduleOccurrenceStatus;
  templateVersion: number;
  createdAt: string;
  updatedAt: string;
}
