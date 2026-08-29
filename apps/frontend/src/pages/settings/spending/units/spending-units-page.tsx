import { zodResolver } from "@hookform/resolvers/zod";
import { useRef, useState } from "react";
import { useForm } from "react-hook-form";
import { Navigate } from "react-router-dom";
import { toast } from "sonner";
import { z } from "zod";

import {
  Button,
  Card,
  CardContent,
  CardDescription,
  CardHeader,
  CardTitle,
  Checkbox,
  Form,
  FormControl,
  FormField,
  FormItem,
  FormLabel,
  FormMessage,
  Input,
  Select,
  SelectContent,
  SelectItem,
  SelectTrigger,
  SelectValue,
} from "@wealthfolio/ui";

import {
  useSpendingUnitMutations,
  useSpendingUnits,
  useSpendingUnitValuations,
} from "@/features/spending/hooks/use-spending-units";
import {
  buildUnitRegistryBundle,
  parseUnitRegistryBundle,
  planUnitRegistryImport,
  type UnitImportPlan,
} from "@/features/spending/lib/unit-portability";
import { useSpendingSettings } from "@/features/spending/hooks/use-spending-settings";

import { SpendingBackLink } from "../components/spending-back-link";

const unitSchema = z.object({
  code: z
    .string()
    .trim()
    .min(1)
    .max(16)
    .regex(/^[A-Za-z0-9_-]+$/, "Use letters, numbers, _ or -."),
  name: z.string().trim().min(1, "Name is required."),
  symbol: z.string().trim().optional(),
  kind: z.enum(["fiat", "custom_currency", "reward"]),
  decimalPlaces: z.coerce.number().int().min(0).max(12),
  valuationUnitCode: z.string().optional(),
  includeInNetWorth: z.boolean(),
});

const valuationSchema = z.object({
  fromUnitCode: z.string().min(1, "Source unit is required."),
  toUnitCode: z.string().min(1, "Reporting unit is required."),
  rate: z.string().refine((value) => Number(value) > 0, "Rate must be positive."),
  effectiveDate: z.string().min(1, "Effective date is required."),
});

type UnitFormValues = z.infer<typeof unitSchema>;
type ValuationFormValues = z.infer<typeof valuationSchema>;

export default function SpendingUnitsPage() {
  const { isEnabled, isLoading: settingsLoading } = useSpendingSettings();
  const { data: units = [], isLoading: unitsLoading } = useSpendingUnits();
  const { data: valuations = [], isLoading: valuationsLoading } = useSpendingUnitValuations();
  const { create, createValuation } = useSpendingUnitMutations();
  const importInputRef = useRef<HTMLInputElement>(null);
  const [importPlan, setImportPlan] = useState<UnitImportPlan | null>(null);
  const [isImporting, setIsImporting] = useState(false);
  const today = new Date().toISOString().slice(0, 10);

  const unitForm = useForm<UnitFormValues>({
    resolver: zodResolver(unitSchema),
    defaultValues: {
      code: "",
      name: "",
      symbol: "",
      kind: "custom_currency",
      decimalPlaces: 2,
      valuationUnitCode: "",
      includeInNetWorth: false,
    },
  });
  const valuationForm = useForm<ValuationFormValues>({
    resolver: zodResolver(valuationSchema),
    defaultValues: {
      fromUnitCode: "",
      toUnitCode: "",
      rate: "",
      effectiveDate: today,
    },
  });

  if (!settingsLoading && !isEnabled) {
    return <Navigate to="/settings/spending" replace />;
  }

  const submitUnit = unitForm.handleSubmit(async (values) => {
    await create.mutateAsync({
      ...values,
      code: values.code.toUpperCase(),
      symbol: values.symbol || null,
      valuationUnitCode: values.valuationUnitCode || null,
    });
    unitForm.reset();
  });
  const submitValuation = valuationForm.handleSubmit(async (values) => {
    await createValuation.mutateAsync({
      id: null,
      fromUnitCode: values.fromUnitCode,
      toUnitCode: values.toUnitCode,
      rate: values.rate,
      effectiveAt: new Date(`${values.effectiveDate}T00:00:00Z`).toISOString(),
      source: "manual",
      sourceRecordId: null,
    });
    valuationForm.reset({ ...values, rate: "" });
  });

  const exportRegistry = () => {
    const bundle = buildUnitRegistryBundle(units, valuations);
    const blob = new Blob([`${JSON.stringify(bundle, null, 2)}\n`], {
      type: "application/json",
    });
    const url = URL.createObjectURL(blob);
    const anchor = document.createElement("a");
    anchor.href = url;
    anchor.download = "wealthfolio-unit-registry-v1.json";
    anchor.click();
    URL.revokeObjectURL(url);
  };

  const reviewImport = async (file: File | undefined) => {
    if (!file) return;
    try {
      const bundle = parseUnitRegistryBundle(await file.text());
      setImportPlan(planUnitRegistryImport(bundle, units, valuations));
    } catch (error) {
      setImportPlan(null);
      toast.error(error instanceof Error ? error.message : "Invalid unit registry file.");
    } finally {
      if (importInputRef.current) importInputRef.current.value = "";
    }
  };

  const confirmImport = async () => {
    if (!importPlan) return;
    setIsImporting(true);
    try {
      for (const unit of importPlan.unitsToCreate) {
        await create.mutateAsync(unit);
      }
      for (const valuation of importPlan.valuationsToCreate) {
        await createValuation.mutateAsync(valuation);
      }
      toast.success(
        `Imported ${importPlan.unitsToCreate.length} units and ${importPlan.valuationsToCreate.length} valuations.`,
      );
      setImportPlan(null);
    } catch {
      toast.error(
        "Import stopped. Review the error, then retry the same file; matched items are skipped.",
      );
    } finally {
      setIsImporting(false);
    }
  };

  return (
    <div className="space-y-6">
      <SpendingBackLink />
      <header className="flex flex-wrap items-start justify-between gap-3">
        <div>
          <h1 className="text-2xl font-semibold tracking-tight">Units and valuations</h1>
          <p className="text-muted-foreground mt-1 max-w-2xl text-sm">
            Register custom currencies, rewards, and credits. Native amounts remain intact even when
            no reporting valuation exists.
          </p>
        </div>
        <div className="flex gap-2">
          <input
            ref={importInputRef}
            className="hidden"
            type="file"
            accept="application/json,.json"
            onChange={(event) => void reviewImport(event.target.files?.[0])}
          />
          <Button
            type="button"
            variant="outline"
            disabled={unitsLoading || valuationsLoading || isImporting}
            onClick={() => importInputRef.current?.click()}
          >
            Review import
          </Button>
          <Button
            type="button"
            variant="outline"
            disabled={unitsLoading || valuationsLoading}
            onClick={exportRegistry}
          >
            Export JSON
          </Button>
        </div>
      </header>

      {importPlan && (
        <Card>
          <CardHeader>
            <CardTitle className="text-base">Review unit registry import</CardTitle>
            <CardDescription>
              Existing stable identities are matched and skipped. No changes occur until you
              confirm.
            </CardDescription>
          </CardHeader>
          <CardContent className="space-y-4">
            <div className="grid gap-2 text-sm sm:grid-cols-4">
              <div>{importPlan.unitsToCreate.length} units to create</div>
              <div>{importPlan.matchedUnitCount} units matched</div>
              <div>{importPlan.valuationsToCreate.length} valuations to create</div>
              <div>{importPlan.matchedValuationCount} valuations matched</div>
            </div>
            <div className="flex justify-end gap-2">
              <Button type="button" variant="ghost" onClick={() => setImportPlan(null)}>
                Cancel
              </Button>
              <Button type="button" disabled={isImporting} onClick={() => void confirmImport()}>
                Confirm import
              </Button>
            </div>
          </CardContent>
        </Card>
      )}

      <div className="grid gap-4 lg:grid-cols-2">
        <Card>
          <CardHeader>
            <CardTitle className="text-base">Register a unit</CardTitle>
            <CardDescription>
              Codes are stable identifiers used by accounts and imports.
            </CardDescription>
          </CardHeader>
          <CardContent>
            <Form {...unitForm}>
              <form className="space-y-4" onSubmit={submitUnit}>
                <div className="grid grid-cols-2 gap-3">
                  <FormField
                    control={unitForm.control}
                    name="code"
                    render={({ field }) => (
                      <FormItem>
                        <FormLabel>Code</FormLabel>
                        <FormControl>
                          <Input placeholder="POINT" {...field} />
                        </FormControl>
                        <FormMessage />
                      </FormItem>
                    )}
                  />
                  <FormField
                    control={unitForm.control}
                    name="symbol"
                    render={({ field }) => (
                      <FormItem>
                        <FormLabel>Symbol</FormLabel>
                        <FormControl>
                          <Input placeholder="pts" {...field} />
                        </FormControl>
                        <FormMessage />
                      </FormItem>
                    )}
                  />
                </div>
                <FormField
                  control={unitForm.control}
                  name="name"
                  render={({ field }) => (
                    <FormItem>
                      <FormLabel>Name</FormLabel>
                      <FormControl>
                        <Input placeholder="Reward points" {...field} />
                      </FormControl>
                      <FormMessage />
                    </FormItem>
                  )}
                />
                <div className="grid grid-cols-2 gap-3">
                  <FormField
                    control={unitForm.control}
                    name="kind"
                    render={({ field }) => (
                      <FormItem>
                        <FormLabel>Kind</FormLabel>
                        <Select value={field.value} onValueChange={field.onChange}>
                          <FormControl>
                            <SelectTrigger>
                              <SelectValue />
                            </SelectTrigger>
                          </FormControl>
                          <SelectContent>
                            <SelectItem value="custom_currency">Custom currency</SelectItem>
                            <SelectItem value="reward">Reward</SelectItem>
                            <SelectItem value="fiat">Fiat</SelectItem>
                          </SelectContent>
                        </Select>
                        <FormMessage />
                      </FormItem>
                    )}
                  />
                  <FormField
                    control={unitForm.control}
                    name="decimalPlaces"
                    render={({ field }) => (
                      <FormItem>
                        <FormLabel>Display decimals</FormLabel>
                        <FormControl>
                          <Input type="number" min={0} max={12} {...field} />
                        </FormControl>
                        <FormMessage />
                      </FormItem>
                    )}
                  />
                </div>
                <FormField
                  control={unitForm.control}
                  name="valuationUnitCode"
                  render={({ field }) => (
                    <FormItem>
                      <FormLabel>Default reporting unit (optional)</FormLabel>
                      <Select
                        value={field.value || "none"}
                        onValueChange={(v) => field.onChange(v === "none" ? "" : v)}
                      >
                        <FormControl>
                          <SelectTrigger>
                            <SelectValue placeholder="No default" />
                          </SelectTrigger>
                        </FormControl>
                        <SelectContent>
                          <SelectItem value="none">No default</SelectItem>
                          {units.map((unit) => (
                            <SelectItem key={unit.code} value={unit.code}>
                              {unit.code} · {unit.name}
                            </SelectItem>
                          ))}
                        </SelectContent>
                      </Select>
                      <FormMessage />
                    </FormItem>
                  )}
                />
                <FormField
                  control={unitForm.control}
                  name="includeInNetWorth"
                  render={({ field }) => (
                    <FormItem className="flex items-center gap-2 space-y-0">
                      <FormControl>
                        <Checkbox checked={field.value} onCheckedChange={field.onChange} />
                      </FormControl>
                      <FormLabel className="font-normal">
                        Include valued amount in net worth
                      </FormLabel>
                    </FormItem>
                  )}
                />
                <Button type="submit" disabled={create.isPending || unitsLoading}>
                  Register unit
                </Button>
              </form>
            </Form>
          </CardContent>
        </Card>

        <Card>
          <CardHeader>
            <CardTitle className="text-base">Add a valuation</CardTitle>
            <CardDescription>
              One source unit equals the entered amount of the reporting unit from this date.
            </CardDescription>
          </CardHeader>
          <CardContent>
            <Form {...valuationForm}>
              <form className="space-y-4" onSubmit={submitValuation}>
                {(["fromUnitCode", "toUnitCode"] as const).map((name) => (
                  <FormField
                    key={name}
                    control={valuationForm.control}
                    name={name}
                    render={({ field }) => (
                      <FormItem>
                        <FormLabel>
                          {name === "fromUnitCode" ? "Source unit" : "Reporting unit"}
                        </FormLabel>
                        <Select value={field.value} onValueChange={field.onChange}>
                          <FormControl>
                            <SelectTrigger>
                              <SelectValue placeholder="Select a unit" />
                            </SelectTrigger>
                          </FormControl>
                          <SelectContent>
                            {units.map((unit) => (
                              <SelectItem key={unit.code} value={unit.code}>
                                {unit.code} · {unit.name}
                              </SelectItem>
                            ))}
                          </SelectContent>
                        </Select>
                        <FormMessage />
                      </FormItem>
                    )}
                  />
                ))}
                <div className="grid grid-cols-2 gap-3">
                  <FormField
                    control={valuationForm.control}
                    name="rate"
                    render={({ field }) => (
                      <FormItem>
                        <FormLabel>Rate</FormLabel>
                        <FormControl>
                          <Input inputMode="decimal" placeholder="0.01" {...field} />
                        </FormControl>
                        <FormMessage />
                      </FormItem>
                    )}
                  />
                  <FormField
                    control={valuationForm.control}
                    name="effectiveDate"
                    render={({ field }) => (
                      <FormItem>
                        <FormLabel>Effective date</FormLabel>
                        <FormControl>
                          <Input type="date" {...field} />
                        </FormControl>
                        <FormMessage />
                      </FormItem>
                    )}
                  />
                </div>
                <Button type="submit" disabled={createValuation.isPending || units.length < 2}>
                  Save valuation
                </Button>
              </form>
            </Form>
          </CardContent>
        </Card>
      </div>

      <Card>
        <CardHeader>
          <CardTitle className="text-base">Registered units</CardTitle>
          <CardDescription>
            Review-required units were discovered from existing historical data.
          </CardDescription>
        </CardHeader>
        <CardContent className="divide-border divide-y p-0">
          {units.map((unit) => (
            <div
              key={unit.code}
              className="flex items-center justify-between gap-4 px-6 py-3 text-sm"
            >
              <div>
                <span className="font-medium">{unit.code}</span>
                <span className="text-muted-foreground ml-2">{unit.name}</span>
              </div>
              <div className="text-muted-foreground text-xs">
                {unit.kind.replace("_", " ")} · {unit.decimalPlaces} decimals
                {unit.needsReview ? " · needs review" : ""}
              </div>
            </div>
          ))}
        </CardContent>
      </Card>
    </div>
  );
}
