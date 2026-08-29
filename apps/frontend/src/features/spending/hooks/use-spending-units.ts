import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { toast } from "sonner";

import { QueryKeys } from "@/lib/query-keys";

import { createUnit, createUnitValuation, listUnits, listUnitValuations } from "../adapters/units";
import type { NewSpendingUnit, NewUnitValuation } from "../types/unit";

export function useSpendingUnits() {
  return useQuery({
    queryKey: [QueryKeys.SPENDING_UNITS],
    queryFn: () => listUnits(false),
    staleTime: 60_000,
  });
}

export function useSpendingUnitValuations() {
  return useQuery({
    queryKey: [QueryKeys.SPENDING_UNIT_VALUATIONS],
    queryFn: listUnitValuations,
    staleTime: 60_000,
  });
}

export function useSpendingUnitMutations() {
  const queryClient = useQueryClient();
  const invalidateUnits = () =>
    queryClient.invalidateQueries({ queryKey: [QueryKeys.SPENDING_UNITS] });
  const invalidateValuations = () =>
    queryClient.invalidateQueries({ queryKey: [QueryKeys.SPENDING_UNIT_VALUATIONS] });

  const create = useMutation({
    mutationFn: (unit: NewSpendingUnit) => createUnit(unit),
    onSuccess: () => {
      invalidateUnits();
      toast.success("Unit created.");
    },
    onError: () => toast.error("Failed to create unit."),
  });
  const createValuation = useMutation({
    mutationFn: (valuation: NewUnitValuation) => createUnitValuation(valuation),
    onSuccess: () => {
      invalidateValuations();
      toast.success("Valuation saved.");
    },
    onError: () => toast.error("Failed to save valuation."),
  });

  return { create, createValuation };
}
